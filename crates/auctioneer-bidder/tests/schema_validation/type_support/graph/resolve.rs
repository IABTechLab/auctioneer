//! Conservative own-source type resolution; dependency internals stay opaque.

use super::{Body, Field, Graph, Id, Refusal, Root, SourceModule, Ty, Variant, unsupported_item};
use crate::schema_validation::operations::source_syntax::{literal_doc, literal_root_doc};
use std::collections::{BTreeMap, BTreeSet};
use std::slice;
use syn::punctuated::Punctuated;

type Parameters = BTreeMap<String, Ty>;
type Nominal = (String, String);

enum ParseRefusal {
    Unsupported,
}

pub(super) fn imported_binding(
    sources: &[SourceModule<'_>],
    module: &str,
    name: &str,
    expected: &[&str],
) -> Result<bool, Refusal> {
    Ok(matches!(
        Registry::new(sources)?.symbol(module, name)?,
        Some(Symbol::Import(path, false, true))
            if path.iter().map(String::as_str).eq(expected.iter().copied())
    ))
}

#[derive(Clone, Copy)]
enum Declaration<'a> {
    Struct(&'a syn::ItemStruct),
    Enum(&'a syn::ItemEnum),
}

impl Declaration<'_> {
    fn generics(&self) -> &syn::Generics {
        match self {
            Self::Struct(item) => &item.generics,
            Self::Enum(item) => &item.generics,
        }
    }

    fn attributes(&self) -> &[syn::Attribute] {
        match self {
            Self::Struct(item) => &item.attrs,
            Self::Enum(item) => &item.attrs,
        }
    }
}

enum Symbol<'a> {
    Declaration(Declaration<'a>),
    Module(&'a syn::ItemMod),
    Import(Vec<String>, bool, bool),
    Unsupported,
}

struct Registry<'a> {
    files: BTreeMap<&'a str, &'a syn::File>,
}

impl<'a> Registry<'a> {
    fn new(sources: &[SourceModule<'a>]) -> Result<Self, Refusal> {
        let mut files = BTreeMap::new();
        for source in sources {
            if source.module.is_empty() {
                return Err(unsupported_item("<source>", "<empty module>"));
            }
            if files.insert(source.module, source.file).is_some() {
                return Err(unsupported_item(source.module, "<duplicate module>"));
            }
        }
        if files.is_empty() {
            return Err(unsupported_item("<source>", "<empty set>"));
        }
        Ok(Self { files })
    }

    fn module(&self, module: &str) -> Result<&'a syn::File, Refusal> {
        let Some(file) = self.files.get(module).copied() else {
            if let Some((parent, name)) = module.rsplit_once("::") {
                return Err(unsupported_item(parent, name));
            }
            return Err(unsupported_item("<source>", module));
        };
        if file.items.is_empty() {
            return Err(unsupported_item(module, "<empty file>"));
        }
        if !file.attrs.iter().all(literal_root_doc) {
            return Err(unsupported_item(module, "<module>"));
        }
        if let Some((parent, name)) = module.rsplit_once("::") {
            let parent_file = self.module(parent)?;
            let declarations = parent_file
                .items
                .iter()
                .filter_map(|item| {
                    if let syn::Item::Mod(child) = item
                        && child.ident == name
                    {
                        Some(child)
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>();
            let [declaration] = declarations.as_slice() else {
                return Err(unsupported_item(parent, name));
            };
            if declaration.content.is_some() || !declaration.attrs.iter().all(literal_doc) {
                return Err(Refusal::UnsupportedItem {
                    module: parent.to_owned(),
                    item: name.to_owned(),
                });
            }
        }
        Ok(file)
    }

    fn symbol(&self, module: &str, name: &str) -> Result<Option<Symbol<'a>>, Refusal> {
        self.symbol_with_attribute_scan(module, name, true)
    }

    fn symbol_without_attribute_scan(
        &self,
        module: &str,
        name: &str,
    ) -> Result<Option<Symbol<'a>>, Refusal> {
        self.symbol_with_attribute_scan(module, name, false)
    }

    fn symbol_with_attribute_scan(
        &self,
        module: &str,
        name: &str,
        scan_attributes: bool,
    ) -> Result<Option<Symbol<'a>>, Refusal> {
        let (resolved, unresolved_import) = self.lookup_symbol(module, name, scan_attributes)?;
        if resolved.is_none() && unresolved_import {
            return Err(unsupported_item(module, name));
        }
        Ok(resolved)
    }

    fn lookup_symbol(
        &self,
        module: &str,
        name: &str,
        scan_attributes: bool,
    ) -> Result<(Option<Symbol<'a>>, bool), Refusal> {
        let file = self.module(module)?;
        let mut found = Vec::new();
        let mut unresolved_import = false;
        let mut glob_prefixes = Vec::new();
        for item in &file.items {
            self.scan_reached_item_attributes(module, item, scan_attributes)?;
            if let Some(symbol) = declaration_symbol(item, name) {
                found.push(symbol);
            }
            if let syn::Item::Macro(macro_item) = item {
                // An item invocation can introduce any declaration in this module.
                if macro_item.ident.is_none() {
                    let macro_name = macro_item
                        .mac
                        .path
                        .segments
                        .iter()
                        .map(|segment| segment.ident.to_string())
                        .collect::<Vec<_>>()
                        .join("::");
                    return Err(unsupported_item(
                        module,
                        &format!("macro invocation {macro_name}"),
                    ));
                }
            }
            if let syn::Item::Use(import) = item {
                let mut entries = Vec::new();
                let mut globs = Vec::new();
                if flatten_use(&import.tree, &[], &mut entries, &mut globs).is_err() {
                    unresolved_import = true;
                    continue;
                }
                glob_prefixes.extend(globs);
                for (alias, path) in entries {
                    if alias == name {
                        found.push(Symbol::Import(
                            path,
                            import.leading_colon.is_some(),
                            import.attrs.iter().all(literal_doc),
                        ));
                    }
                }
            }
        }
        if found.is_empty() {
            for prefix in glob_prefixes {
                if self.glob_may_bind(module, &prefix, name)? {
                    found.push(Symbol::Unsupported);
                    break;
                }
            }
        }
        if found.len() > 1 {
            return Err(unsupported_item(module, name));
        }
        let resolved = found.pop();
        if matches!(resolved, Some(Symbol::Unsupported)) {
            return Err(unsupported_item(module, name));
        }
        Ok((resolved, unresolved_import))
    }

    fn scan_reached_item_attributes(
        &self,
        module: &str,
        item: &syn::Item,
        enabled: bool,
    ) -> Result<(), Refusal> {
        if !enabled {
            return Ok(());
        }
        let attributes =
            item_attributes(item).ok_or_else(|| unsupported_item(module, "<opaque item>"))?;
        self.reached_item_attributes(module, item, attributes)
    }

    fn reached_item_attributes(
        &self,
        module: &str,
        source_item: &syn::Item,
        attrs: &[syn::Attribute],
    ) -> Result<(), Refusal> {
        let item_identity = item_name(source_item);
        for attr in attrs {
            if non_expanding_attribute(attr) {
                continue;
            }
            self.attributes(module, &item_identity, slice::from_ref(attr), false)?;
        }
        Ok(())
    }

    fn glob_may_bind(&self, module: &str, prefix: &[String], name: &str) -> Result<bool, Refusal> {
        if prefix.is_empty() {
            return Ok(true);
        }
        let target = absolute_path(module, prefix, false)
            .map_err(|_error| unsupported_item(module, name))?;
        if !self.files.contains_key(target.as_str()) {
            return Ok(true);
        }
        let target_file = self.module(&target)?;
        for source_item in &target_file.items {
            let Some(attributes) = item_attributes(source_item) else {
                return Ok(true);
            };
            if !attributes.iter().all(non_expanding_attribute)
                || item_may_declare_name(source_item, name)
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn named(
        &self,
        module: &str,
        item: &str,
        parts: &[String],
        absolute: bool,
        arguments: &[Ty],
        imports: &mut BTreeSet<Nominal>,
    ) -> Result<Ty, Refusal> {
        let (first, tail) = parts
            .split_first()
            .ok_or_else(|| unsupported_item(module, "<empty path>"))?;
        if !absolute && !matches!(first.as_str(), "crate" | "self" | "super") {
            let (lookup, unresolved_import) = self.lookup_symbol(module, first, true)?;
            if let Some(binding) = lookup {
                return match binding {
                    Symbol::Declaration(_) if tail.is_empty() => Ok(Ty::Own(Id {
                        module: module.to_owned(),
                        name: first.clone(),
                        arguments: arguments.to_vec(),
                    })),
                    Symbol::Module(child) => {
                        if !child.attrs.iter().all(literal_doc) || child.content.is_some() {
                            return Err(unsupported_item(module, first));
                        }
                        let path = [module, &parts.join("::")].join("::");
                        self.qualified(module, item, &path, arguments, imports)
                    }
                    Symbol::Import(path, rooted, enabled) => {
                        if !enabled || !imports.insert((module.to_owned(), first.clone())) {
                            return Err(unsupported_item(module, first));
                        }
                        if tail.is_empty()
                            && let Some(name) = foreign(&path.join("::"))
                        {
                            return external(name, arguments)
                                .map_err(|_error| unsupported_item(module, first));
                        }
                        if !tail.is_empty() {
                            // A type alias followed by an associated path is outside
                            // this structural resolver's supported language.
                            self.named(module, first, &path, rooted, arguments, imports)?;
                            return Err(unsupported_item(module, first));
                        }
                        let joined = [path.as_slice(), tail].concat();
                        self.named(module, item, &joined, rooted, arguments, imports)
                    }
                    Symbol::Declaration(_) | Symbol::Unsupported => {
                        Err(unsupported_item(module, first))
                    }
                };
            }
            if unresolved_import {
                if let Some(name) = foreign(&parts.join("::")) {
                    return external(name, arguments)
                        .map_err(|_error| unsupported_item(module, first));
                }
                return Err(unsupported_item(module, first));
            }
            if tail.is_empty()
                && let Some(name) = prelude(first)
            {
                return external(name, arguments).map_err(|_error| unsupported_item(module, item));
            }
        }
        let path = absolute_path(module, parts, absolute)
            .map_err(|_error| unsupported_item(module, item))?;
        self.qualified(module, item, &path, arguments, imports)
    }

    fn qualified(
        &self,
        source_module: &str,
        source_item: &str,
        path: &str,
        arguments: &[Ty],
        imports: &mut BTreeSet<Nominal>,
    ) -> Result<Ty, Refusal> {
        if let Some(name) = foreign(path) {
            return external(name, arguments)
                .map_err(|_error| unsupported_item(source_module, source_item));
        }
        let (module, name) = path
            .rsplit_once("::")
            .ok_or_else(|| unsupported_item(source_module, source_item))?;
        match self.symbol(module, name)? {
            Some(Symbol::Declaration(_)) => Ok(Ty::Own(Id {
                module: module.to_owned(),
                name: name.to_owned(),
                arguments: arguments.to_vec(),
            })),
            Some(Symbol::Import(target, rooted, enabled)) => {
                if !enabled || !imports.insert((module.to_owned(), name.to_owned())) {
                    return Err(unsupported_item(module, name));
                }
                self.named(module, source_item, &target, rooted, arguments, imports)
            }
            Some(Symbol::Module(_) | Symbol::Unsupported) => Err(unsupported_item(module, name)),
            None => Err(unsupported_item(source_module, source_item)),
        }
    }

    fn ty(
        &self,
        module: &str,
        item: &str,
        value: &syn::Type,
        parameters: &Parameters,
    ) -> Result<Ty, Refusal> {
        if let syn::Type::Paren(group) = value {
            return self.ty(module, item, &group.elem, parameters);
        }
        if let syn::Type::Group(group) = value {
            return self.ty(module, item, &group.elem, parameters);
        }
        if let syn::Type::Tuple(tuple) = value
            && tuple.elems.is_empty()
        {
            return Ok(Ty::External("()", Vec::new()));
        }
        let syn::Type::Path(ty) = value else {
            return Err(unsupported_item(module, item));
        };
        if ty.qself.is_some() {
            return Err(unsupported_item(module, item));
        }
        let mut parts = Vec::new();
        let mut arguments = Vec::new();
        for (index, segment) in ty.path.segments.iter().enumerate() {
            parts.push(segment.ident.to_string());
            if !matches!(segment.arguments, syn::PathArguments::None) {
                if index.checked_add(1) != Some(ty.path.segments.len()) {
                    return Err(unsupported_item(module, item));
                }
                let syn::PathArguments::AngleBracketed(actual) = &segment.arguments else {
                    return Err(unsupported_item(module, item));
                };
                for argument in &actual.args {
                    let syn::GenericArgument::Type(argument_type) = argument else {
                        return Err(unsupported_item(module, item));
                    };
                    arguments.push(self.ty(module, item, argument_type, parameters)?);
                }
            }
        }
        if ty.path.leading_colon.is_none()
            && let [name] = parts.as_slice()
            && let Some(parameter) = parameters.get(name)
        {
            if !arguments.is_empty() {
                return Err(unsupported_item(module, item));
            }
            return Ok(parameter.clone());
        }
        self.named(
            module,
            item,
            &parts,
            ty.path.leading_colon.is_some(),
            &arguments,
            &mut BTreeSet::new(),
        )
    }

    fn declaration(&self, id: &Id) -> Result<Declaration<'a>, Refusal> {
        let Some(Symbol::Declaration(declaration)) = self.symbol(&id.module, &id.name)? else {
            return Err(unsupported_item(&id.module, &id.name));
        };
        Ok(declaration)
    }

    fn body(&self, id: &Id, template: bool) -> Result<Body, Refusal> {
        let declaration = self.declaration(id)?;
        self.attributes(&id.module, &id.name, declaration.attributes(), false)?;
        let names = generic_names(declaration.generics())
            .map_err(|_error| unsupported_item(&id.module, &id.name))?;
        let values = if template {
            names
                .iter()
                .map(|name| Ty::Parameter(name.clone()))
                .collect::<Vec<_>>()
        } else {
            id.arguments.clone()
        };
        if names.len() != values.len() {
            return Err(unsupported_item(&id.module, &id.name));
        }
        let parameters = names.into_iter().zip(values).collect::<Parameters>();
        match declaration {
            Declaration::Struct(model) => Ok(Body::Struct(self.fields(
                &id.module,
                &id.name,
                &model.fields,
                &parameters,
            )?)),
            Declaration::Enum(model) => {
                let mut variants = Vec::new();
                for variant in &model.variants {
                    let variant_name = format!("{}::{}", id.name, variant.ident);
                    self.attributes(&id.module, &variant_name, &variant.attrs, true)?;
                    variants.push(Variant {
                        name: variant.ident.to_string(),
                        fields: self.fields(
                            &id.module,
                            &variant_name,
                            &variant.fields,
                            &parameters,
                        )?,
                    });
                }
                Ok(Body::Enum(variants))
            }
        }
    }

    fn fields(
        &self,
        module: &str,
        owner: &str,
        fields: &syn::Fields,
        parameters: &Parameters,
    ) -> Result<Vec<Field>, Refusal> {
        let mut result = Vec::new();
        for (index, field) in fields.iter().enumerate() {
            let name = field
                .ident
                .as_ref()
                .map_or_else(|| index.to_string(), ToString::to_string);
            let item = format!("{owner}.{name}");
            self.attributes(module, &item, &field.attrs, true)?;
            result.push(Field {
                name,
                ty: self.ty(module, &item, &field.ty, parameters)?,
            });
        }
        Ok(result)
    }

    fn unshadowed_prefix(&self, module: &str, name: &str, item: &str) -> Result<(), Refusal> {
        // Do not evaluate cfg or chase aliases to establish a macro crate's identity.
        if self.files.contains_key(name) {
            return Err(unsupported_item(module, item));
        }
        let mut scope = module;
        loop {
            if self.symbol_without_attribute_scan(scope, name)?.is_some() {
                return Err(unsupported_item(module, item));
            }
            let Some((parent, _)) = scope.rsplit_once("::") else {
                return Ok(());
            };
            scope = parent;
        }
    }

    fn attributes(
        &self,
        module: &str,
        item: &str,
        attrs: &[syn::Attribute],
        field: bool,
    ) -> Result<(), Refusal> {
        for attr in attrs {
            if literal_doc(attr) {
                continue;
            }
            if attr.path().is_ident("serde") || attr.path().is_ident("openrtb_metadata") {
                let name = if attr.path().is_ident("serde") {
                    "serde"
                } else {
                    "openrtb_metadata"
                };
                if self.symbol_without_attribute_scan(module, name)?.is_some() {
                    return Err(unsupported_item(module, item));
                }
                continue;
            }
            if attr.path().is_ident("expect")
                || attr.path().is_ident("repr")
                || field && attr.path().is_ident("default")
            {
                continue;
            }
            if !field && attr.path().is_ident("derive") {
                let entries = attr
                    .parse_args_with(Punctuated::<syn::Path, syn::Token![,]>::parse_terminated)
                    .map_err(|_error| unsupported_item(module, item))?;
                for path in entries {
                    if path
                        .segments
                        .iter()
                        .any(|segment| !matches!(segment.arguments, syn::PathArguments::None))
                    {
                        return Err(unsupported_item(module, item));
                    }
                    let name = path
                        .segments
                        .iter()
                        .map(|segment| segment.ident.to_string())
                        .collect::<Vec<_>>()
                        .join("::");
                    if name == "auctioneer_macros::OpenRtbFieldMetadata" {
                        self.unshadowed_prefix(module, "auctioneer_macros", item)?;
                        continue;
                    }
                    if matches!(name.as_str(), "Serialize" | "Deserialize") {
                        let Some(Symbol::Import(target, _, true)) =
                            self.symbol_without_attribute_scan(module, &name)?
                        else {
                            return Err(unsupported_item(module, item));
                        };
                        if target != ["serde".to_owned(), name] {
                            return Err(unsupported_item(module, item));
                        }
                        self.unshadowed_prefix(module, "serde", item)?;
                    } else if !matches!(
                        name.as_str(),
                        "Clone"
                            | "Copy"
                            | "Debug"
                            | "Default"
                            | "PartialEq"
                            | "Eq"
                            | "PartialOrd"
                            | "Ord"
                            | "Hash"
                    ) || self.symbol_without_attribute_scan(module, &name)?.is_some()
                    {
                        return Err(unsupported_item(module, item));
                    } else {
                        // Recognized built-in derive; it cannot alter ownership fields.
                    }
                }
                continue;
            }
            return Err(unsupported_item(module, item));
        }
        Ok(())
    }
}

fn item_attributes(item: &syn::Item) -> Option<&[syn::Attribute]> {
    if let syn::Item::Const(constant) = item {
        return Some(&constant.attrs);
    }
    if let syn::Item::Enum(enumeration) = item {
        return Some(&enumeration.attrs);
    }
    if let syn::Item::ExternCrate(external_crate) = item {
        return Some(&external_crate.attrs);
    }
    if let syn::Item::Fn(function) = item {
        return Some(&function.attrs);
    }
    if let syn::Item::ForeignMod(foreign_mod) = item {
        return Some(&foreign_mod.attrs);
    }
    if let syn::Item::Impl(implementation) = item {
        return Some(&implementation.attrs);
    }
    if let syn::Item::Macro(macro_item) = item {
        return Some(&macro_item.attrs);
    }
    if let syn::Item::Mod(module) = item {
        return Some(&module.attrs);
    }
    if let syn::Item::Static(static_item) = item {
        return Some(&static_item.attrs);
    }
    if let syn::Item::Struct(structure) = item {
        return Some(&structure.attrs);
    }
    if let syn::Item::Trait(trait_item) = item {
        return Some(&trait_item.attrs);
    }
    if let syn::Item::TraitAlias(trait_alias) = item {
        return Some(&trait_alias.attrs);
    }
    if let syn::Item::Type(type_alias) = item {
        return Some(&type_alias.attrs);
    }
    if let syn::Item::Union(union_item) = item {
        return Some(&union_item.attrs);
    }
    if let syn::Item::Use(use_item) = item {
        return Some(&use_item.attrs);
    }
    None
}

fn declaration_symbol<'a>(source_item: &'a syn::Item, name: &str) -> Option<Symbol<'a>> {
    match source_item {
        syn::Item::Struct(model) if model.ident == name => {
            Some(Symbol::Declaration(Declaration::Struct(model)))
        }
        syn::Item::Enum(model) if model.ident == name => {
            Some(Symbol::Declaration(Declaration::Enum(model)))
        }
        syn::Item::Mod(child) if child.ident == name => Some(Symbol::Module(child)),
        syn::Item::Type(alias) if alias.ident == name => Some(Symbol::Unsupported),
        syn::Item::Union(model) if model.ident == name => Some(Symbol::Unsupported),
        syn::Item::Trait(model) if model.ident == name => Some(Symbol::Unsupported),
        syn::Item::TraitAlias(alias) if alias.ident == name => Some(Symbol::Unsupported),
        syn::Item::ExternCrate(external_crate)
            if external_crate.ident == name
                || external_crate
                    .rename
                    .as_ref()
                    .is_some_and(|(_, alias)| alias == name) =>
        {
            Some(Symbol::Unsupported)
        }
        syn::Item::Const(_)
        | syn::Item::Fn(_)
        | syn::Item::ForeignMod(_)
        | syn::Item::Impl(_)
        | syn::Item::Macro(_)
        | syn::Item::Static(_)
        | syn::Item::Use(_)
        | syn::Item::Verbatim(_)
        | _ => None,
    }
}

fn non_expanding_attribute(attribute: &syn::Attribute) -> bool {
    attribute.path().is_ident("doc")
        || [
            "cfg", "allow", "expect", "inline", "must_use", "repr", "test",
        ]
        .iter()
        .any(|name| attribute.path().is_ident(name))
}

fn item_name(source_item: &syn::Item) -> String {
    match source_item {
        syn::Item::Const(item) => item.ident.to_string(),
        syn::Item::Enum(item) => item.ident.to_string(),
        syn::Item::ExternCrate(item) => item.ident.to_string(),
        syn::Item::Fn(item) => item.sig.ident.to_string(),
        syn::Item::ForeignMod(_) => "extern block".to_owned(),
        syn::Item::Impl(_) => "impl block".to_owned(),
        syn::Item::Macro(item) => item
            .ident
            .as_ref()
            .map_or_else(|| "macro invocation".to_owned(), ToString::to_string),
        syn::Item::Mod(item) => item.ident.to_string(),
        syn::Item::Static(item) => item.ident.to_string(),
        syn::Item::Struct(item) => item.ident.to_string(),
        syn::Item::Trait(item) => item.ident.to_string(),
        syn::Item::TraitAlias(item) => item.ident.to_string(),
        syn::Item::Type(item) => item.ident.to_string(),
        syn::Item::Union(item) => item.ident.to_string(),
        syn::Item::Use(_) => "use declaration".to_owned(),
        syn::Item::Verbatim(_) | _ => "<opaque item>".to_owned(),
    }
}

fn item_may_declare_name(item: &syn::Item, name: &str) -> bool {
    if let syn::Item::Enum(enumeration) = item {
        return enumeration.ident == name;
    }
    if let syn::Item::ExternCrate(external_crate) = item {
        return external_crate.ident == name
            || external_crate
                .rename
                .as_ref()
                .is_some_and(|(_, alias)| alias == name);
    }
    if let syn::Item::Mod(module) = item {
        return module.ident == name;
    }
    if let syn::Item::Struct(structure) = item {
        return structure.ident == name;
    }
    if let syn::Item::Trait(trait_item) = item {
        return trait_item.ident == name;
    }
    if let syn::Item::TraitAlias(trait_alias) = item {
        return trait_alias.ident == name;
    }
    if let syn::Item::Type(type_alias) = item {
        return type_alias.ident == name;
    }
    if let syn::Item::Union(union_item) = item {
        return union_item.ident == name;
    }
    if let syn::Item::Use(use_item) = item {
        let mut entries = Vec::new();
        let mut nested_globs = Vec::new();
        if flatten_use(&use_item.tree, &[], &mut entries, &mut nested_globs).is_err()
            || !nested_globs.is_empty()
        {
            return true;
        }
        return entries.iter().any(|(alias, _path)| alias == name);
    }
    if let syn::Item::Const(_) = item {
        return false;
    }
    if let syn::Item::Fn(_) = item {
        return false;
    }
    if let syn::Item::ForeignMod(_) = item {
        return false;
    }
    if let syn::Item::Impl(_) = item {
        return false;
    }
    if let syn::Item::Static(_) = item {
        return false;
    }
    true
}

fn flatten_use(
    tree: &syn::UseTree,
    prefix: &[String],
    entries: &mut Vec<(String, Vec<String>)>,
    globs: &mut Vec<Vec<String>>,
) -> Result<(), ParseRefusal> {
    match tree {
        syn::UseTree::Path(path) => {
            let mut next = prefix.to_vec();
            next.push(path.ident.to_string());
            flatten_use(&path.tree, &next, entries, globs)?;
        }
        syn::UseTree::Name(name) => {
            let mut path = prefix.to_vec();
            if name.ident != "self" {
                path.push(name.ident.to_string());
            }
            let Some(alias) = path.last().cloned() else {
                return Err(ParseRefusal::Unsupported);
            };
            entries.push((alias, path));
        }
        syn::UseTree::Rename(rename) => {
            if rename.rename != "_" {
                let mut path = prefix.to_vec();
                if rename.ident != "self" {
                    path.push(rename.ident.to_string());
                }
                entries.push((rename.rename.to_string(), path));
            }
        }
        syn::UseTree::Group(group) => {
            for child in &group.items {
                flatten_use(child, prefix, entries, globs)?;
            }
        }
        syn::UseTree::Glob(_) => globs.push(prefix.to_vec()),
    }
    Ok(())
}

fn absolute_path(module: &str, parts: &[String], absolute: bool) -> Result<String, ParseRefusal> {
    let Some((first, rest)) = parts.split_first() else {
        return Err(ParseRefusal::Unsupported);
    };
    let scope = module
        .split("::")
        .map(ToOwned::to_owned)
        .collect::<Vec<_>>();
    let Some(root) = scope.first().cloned() else {
        return Err(ParseRefusal::Unsupported);
    };
    if absolute {
        if matches!(first.as_str(), "crate" | "self" | "super") {
            return Err(ParseRefusal::Unsupported);
        }
        return Ok(parts.join("::"));
    }
    if first == "crate" {
        return Ok([vec![root].as_slice(), rest].concat().join("::"));
    }
    if first == "self" {
        return Ok([scope.as_slice(), rest].concat().join("::"));
    }
    if first == "super" {
        let mut parent = scope;
        let mut tail = parts;
        while let Some((head, remaining)) = tail.split_first() {
            if head != "super" {
                break;
            }
            if parent.len() <= 1 {
                return Err(ParseRefusal::Unsupported);
            }
            parent.pop();
            tail = remaining;
        }
        return Ok([parent.as_slice(), tail].concat().join("::"));
    }
    Ok(parts.join("::"))
}

fn generic_names(generics: &syn::Generics) -> Result<Vec<String>, ParseRefusal> {
    if generics.where_clause.is_some() {
        return Err(ParseRefusal::Unsupported);
    }
    let mut names = Vec::new();
    for generic in &generics.params {
        let syn::GenericParam::Type(parameter) = generic else {
            return Err(ParseRefusal::Unsupported);
        };
        if !parameter.bounds.is_empty()
            || parameter.default.is_some()
            || !parameter.attrs.is_empty()
        {
            return Err(ParseRefusal::Unsupported);
        }
        let name = parameter.ident.to_string();
        if names.contains(&name) {
            return Err(ParseRefusal::Unsupported);
        }
        names.push(name);
    }
    Ok(names)
}

fn prelude(name: &str) -> Option<&'static str> {
    match name {
        "String" => Some("std::string::String"),
        "Option" => Some("core::option::Option"),
        "Vec" => Some("std::vec::Vec"),
        "Box" => Some("std::boxed::Box"),
        "bool" => Some("core::primitive::bool"),
        "char" => Some("core::primitive::char"),
        "str" => Some("core::primitive::str"),
        "u8" => Some("core::primitive::u8"),
        "u16" => Some("core::primitive::u16"),
        "u32" => Some("core::primitive::u32"),
        "u64" => Some("core::primitive::u64"),
        "u128" => Some("core::primitive::u128"),
        "usize" => Some("core::primitive::usize"),
        "i8" => Some("core::primitive::i8"),
        "i16" => Some("core::primitive::i16"),
        "i32" => Some("core::primitive::i32"),
        "i64" => Some("core::primitive::i64"),
        "i128" => Some("core::primitive::i128"),
        "isize" => Some("core::primitive::isize"),
        "f32" => Some("core::primitive::f32"),
        "f64" => Some("core::primitive::f64"),
        _ => None,
    }
}

fn foreign(path: &str) -> Option<&'static str> {
    match path {
        "std::string::String" | "alloc::string::String" => Some("std::string::String"),
        "std::boxed::Box" | "alloc::boxed::Box" => Some("std::boxed::Box"),
        "std::vec::Vec" | "alloc::vec::Vec" => Some("std::vec::Vec"),
        "std::option::Option" | "core::option::Option" => Some("core::option::Option"),
        "std::collections::BTreeMap" | "alloc::collections::BTreeMap" => {
            Some("std::collections::BTreeMap")
        }
        "serde_json::Map" => Some("serde_json::Map"),
        "serde_json::Value" => Some("serde_json::Value"),
        "serde_json::Number" => Some("serde_json::Number"),
        "serde_json::value::RawValue" => Some("serde_json::value::RawValue"),
        _ => path
            .strip_prefix("core::primitive::")
            .or_else(|| path.strip_prefix("std::primitive::"))
            .and_then(prelude)
            .filter(|name| name.starts_with("core::primitive::")),
    }
}

fn external(name: &'static str, arguments: &[Ty]) -> Result<Ty, ParseRefusal> {
    let count = match name {
        "std::boxed::Box" | "std::vec::Vec" | "core::option::Option" => 1,
        "std::collections::BTreeMap" | "serde_json::Map" => 2,
        _ => 0,
    };
    if arguments.len() != count {
        return Err(ParseRefusal::Unsupported);
    }
    if name == "serde_json::Map"
        && arguments
            != [
                Ty::External("std::string::String", Vec::new()),
                Ty::External("serde_json::Value", Vec::new()),
            ]
    {
        return Err(ParseRefusal::Unsupported);
    }
    Ok(Ty::External(name, arguments.to_vec()))
}

fn field_types(body: &Body) -> Vec<&Ty> {
    match body {
        Body::Struct(fields) => fields.iter().map(|field| &field.ty).collect(),
        Body::Enum(variants) => variants
            .iter()
            .flat_map(|variant| variant.fields.iter().map(|field| &field.ty))
            .collect(),
    }
}

fn own_types(ty: &Ty, output: &mut Vec<Id>) {
    match ty {
        Ty::Own(id) => {
            output.push(id.clone());
            for argument in &id.arguments {
                own_types(argument, output);
            }
        }
        Ty::External(_, arguments) => {
            for argument in arguments {
                own_types(argument, output);
            }
        }
        Ty::Parameter(_) => {}
    }
}

fn check_templates(
    registry: &Registry<'_>,
    id: &Id,
    visiting: &mut BTreeSet<Nominal>,
    done: &mut BTreeSet<Nominal>,
) -> Result<(), Refusal> {
    let key = (id.module.clone(), id.name.clone());
    if done.contains(&key) {
        return Ok(());
    }
    if !visiting.insert(key.clone()) {
        return Err(unsupported_item(&id.module, &id.name));
    }
    let body = registry.body(id, true)?;
    let mut children = Vec::new();
    for ty in field_types(&body) {
        own_types(ty, &mut children);
    }
    for child in children {
        check_templates(registry, &child, visiting, done)?;
    }
    visiting.remove(&key);
    done.insert(key);
    Ok(())
}

fn expand(
    registry: &Registry<'_>,
    id: &Id,
    nodes: &mut BTreeMap<Id, Body>,
    visiting: &mut BTreeSet<Id>,
) -> Result<(), Refusal> {
    if nodes.contains_key(id) {
        return Ok(());
    }
    if !visiting.insert(id.clone()) {
        return Err(unsupported_item(&id.module, &id.name));
    }
    let body = registry.body(id, false)?;
    let mut children = Vec::new();
    for ty in field_types(&body) {
        own_types(ty, &mut children);
    }
    for child in children {
        expand(registry, &child, nodes, visiting)?;
    }
    visiting.remove(id);
    nodes.insert(id.clone(), body);
    Ok(())
}

pub(super) fn resolve_type(
    sources: &[SourceModule<'_>],
    module: &str,
    ty: &syn::Type,
) -> Result<Ty, Refusal> {
    Registry::new(sources)?.ty(module, "<type>", ty, &Parameters::new())
}

pub(super) fn derive(sources: &[SourceModule<'_>], roots: &[Root<'_>]) -> Result<Graph, Refusal> {
    let registry = Registry::new(sources)?;
    if roots.is_empty() {
        return Err(unsupported_item("<graph>", "<roots>"));
    }
    let mut result = Graph {
        roots: Vec::new(),
        nodes: BTreeMap::new(),
    };
    let mut templates = BTreeSet::new();
    for root in roots {
        let Ty::Own(id) = registry.named(
            root.module,
            root.name,
            &[root.name.to_owned()],
            false,
            &[],
            &mut BTreeSet::new(),
        )?
        else {
            return Err(unsupported_item(root.module, root.name));
        };
        check_templates(&registry, &id, &mut BTreeSet::new(), &mut templates)?;
        expand(&registry, &id, &mut result.nodes, &mut BTreeSet::new())?;
        result.roots.push(id);
    }
    Ok(result)
}
