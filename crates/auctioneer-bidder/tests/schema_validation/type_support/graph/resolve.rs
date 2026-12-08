//! Conservative own-source type resolution; dependency internals stay opaque.

use super::{Body, Field, Graph, Id, Refusal, Root, SourceModule, Ty, Variant};
use crate::schema_validation::operations::source_syntax::{literal_doc, literal_root_doc};
use std::collections::{BTreeMap, BTreeSet};
use std::slice::from_ref;
use syn::punctuated::Punctuated;

type Parameters = BTreeMap<String, Ty>;
type Nominal = (String, String);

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
            if source.module.is_empty()
                || source.file.items.is_empty()
                || !source.file.attrs.iter().all(literal_root_doc)
                || files.insert(source.module, source.file).is_some()
            {
                return Err(Refusal::Unsupported);
            }
            for item in &source.file.items {
                if matches!(item, syn::Item::Macro(_) | syn::Item::ExternCrate(_)) {
                    return Err(Refusal::Unsupported);
                }
                if let syn::Item::Use(import) = item {
                    let mut entries = Vec::new();
                    flatten_use(&import.tree, &[], &mut entries)?;
                }
                if let syn::Item::Mod(module) = item
                    && module
                        .attrs
                        .iter()
                        .any(|attr| attr.path().is_ident("macro_use"))
                {
                    return Err(Refusal::Unsupported);
                }
            }
        }
        if files.is_empty() {
            return Err(Refusal::Unsupported);
        }
        let registry = Self { files };
        // An unvisited item can still expand into bindings in this module.
        // Inspect its attributes, not its body or nested lexical scopes.
        for source in sources {
            for syntax in &source.file.items {
                let attrs = match syntax {
                    syn::Item::Const(item) => &item.attrs,
                    syn::Item::Enum(item) => &item.attrs,
                    syn::Item::Fn(item) => &item.attrs,
                    syn::Item::ForeignMod(item) => &item.attrs,
                    syn::Item::Impl(item) => &item.attrs,
                    syn::Item::Mod(item) => &item.attrs,
                    syn::Item::Static(item) => &item.attrs,
                    syn::Item::Struct(item) => &item.attrs,
                    syn::Item::Trait(item) => &item.attrs,
                    syn::Item::TraitAlias(item) => &item.attrs,
                    syn::Item::Type(item) => &item.attrs,
                    syn::Item::Union(item) => &item.attrs,
                    syn::Item::Use(item) => &item.attrs,
                    syn::Item::ExternCrate(_)
                    | syn::Item::Macro(_)
                    | syn::Item::Verbatim(_)
                    | _ => return Err(Refusal::Unsupported),
                };
                for attr in attrs {
                    if !inert_attribute(&attr.meta)? {
                        registry.attributes(source.module, from_ref(attr), false)?;
                    }
                }
            }
        }
        Ok(registry)
    }

    fn module(&self, module: &str) -> Result<&'a syn::File, Refusal> {
        let file = *self.files.get(module).ok_or(Refusal::Unsupported)?;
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
                return Err(Refusal::Unsupported);
            };
            if declaration.content.is_some() || !declaration.attrs.iter().all(literal_doc) {
                return Err(Refusal::Unsupported);
            }
        }
        Ok(file)
    }

    fn symbol(&self, module: &str, name: &str) -> Result<Option<Symbol<'a>>, Refusal> {
        let file = self.module(module)?;
        let mut found = Vec::new();
        for item in &file.items {
            if let syn::Item::Struct(model) = item
                && model.ident == name
            {
                found.push(Symbol::Declaration(Declaration::Struct(model)));
            }
            if let syn::Item::Enum(model) = item
                && model.ident == name
            {
                found.push(Symbol::Declaration(Declaration::Enum(model)));
            }
            if let syn::Item::Mod(child) = item
                && child.ident == name
            {
                found.push(Symbol::Module(child));
            }
            if let syn::Item::Type(alias) = item
                && alias.ident == name
            {
                found.push(Symbol::Unsupported);
            }
            if let syn::Item::Union(model) = item
                && model.ident == name
            {
                found.push(Symbol::Unsupported);
            }
            if let syn::Item::Trait(model) = item
                && model.ident == name
            {
                found.push(Symbol::Unsupported);
            }
            if let syn::Item::TraitAlias(alias) = item
                && alias.ident == name
            {
                found.push(Symbol::Unsupported);
            }
            if let syn::Item::Use(import) = item {
                let mut entries = Vec::new();
                flatten_use(&import.tree, &[], &mut entries)?;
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
        if found.len() > 1 {
            return Err(Refusal::Unsupported);
        }
        Ok(found.pop())
    }

    fn named(
        &self,
        module: &str,
        parts: &[String],
        absolute: bool,
        arguments: &[Ty],
        imports: &mut BTreeSet<Nominal>,
    ) -> Result<Ty, Refusal> {
        let (first, tail) = parts.split_first().ok_or(Refusal::Unsupported)?;
        if !absolute && !matches!(first.as_str(), "crate" | "self" | "super") {
            if let Some(symbol) = self.symbol(module, first)? {
                return match symbol {
                    Symbol::Declaration(_) if tail.is_empty() => Ok(Ty::Own(Id {
                        module: module.to_owned(),
                        name: first.clone(),
                        arguments: arguments.to_vec(),
                    })),
                    Symbol::Module(child) => {
                        if !child.attrs.iter().all(literal_doc) || child.content.is_some() {
                            return Err(Refusal::Unsupported);
                        }
                        let path = [module, &parts.join("::")].join("::");
                        self.qualified(&path, arguments, imports)
                    }
                    Symbol::Import(path, rooted, enabled) => {
                        if !enabled || !imports.insert((module.to_owned(), first.clone())) {
                            return Err(Refusal::Unsupported);
                        }
                        let joined = [path.as_slice(), tail].concat();
                        self.named(module, &joined, rooted, arguments, imports)
                    }
                    Symbol::Declaration(_) | Symbol::Unsupported => Err(Refusal::Unsupported),
                };
            }
            if tail.is_empty()
                && let Some(name) = prelude(first)
            {
                return external(name, arguments);
            }
        }
        let path = absolute_path(module, parts, absolute)?;
        self.qualified(&path, arguments, imports)
    }

    fn qualified(
        &self,
        path: &str,
        arguments: &[Ty],
        imports: &mut BTreeSet<Nominal>,
    ) -> Result<Ty, Refusal> {
        if let Some(name) = foreign(path) {
            return external(name, arguments);
        }
        let (module, name) = path.rsplit_once("::").ok_or(Refusal::Unsupported)?;
        match self.symbol(module, name)? {
            Some(Symbol::Declaration(_)) => Ok(Ty::Own(Id {
                module: module.to_owned(),
                name: name.to_owned(),
                arguments: arguments.to_vec(),
            })),
            Some(Symbol::Import(target, rooted, enabled)) => {
                if !enabled || !imports.insert((module.to_owned(), name.to_owned())) {
                    return Err(Refusal::Unsupported);
                }
                self.named(module, &target, rooted, arguments, imports)
            }
            Some(Symbol::Module(_) | Symbol::Unsupported) | None => Err(Refusal::Unsupported),
        }
    }

    fn ty(&self, module: &str, value: &syn::Type, parameters: &Parameters) -> Result<Ty, Refusal> {
        if let syn::Type::Paren(group) = value {
            return self.ty(module, &group.elem, parameters);
        }
        if let syn::Type::Group(group) = value {
            return self.ty(module, &group.elem, parameters);
        }
        if let syn::Type::Tuple(tuple) = value
            && tuple.elems.is_empty()
        {
            return Ok(Ty::External("()", Vec::new()));
        }
        let syn::Type::Path(ty) = value else {
            return Err(Refusal::Unsupported);
        };
        if ty.qself.is_some() {
            return Err(Refusal::Unsupported);
        }
        let mut parts = Vec::new();
        let mut arguments = Vec::new();
        for (index, segment) in ty.path.segments.iter().enumerate() {
            parts.push(segment.ident.to_string());
            if !matches!(segment.arguments, syn::PathArguments::None) {
                if index.checked_add(1) != Some(ty.path.segments.len()) {
                    return Err(Refusal::Unsupported);
                }
                let syn::PathArguments::AngleBracketed(actual) = &segment.arguments else {
                    return Err(Refusal::Unsupported);
                };
                for argument in &actual.args {
                    let syn::GenericArgument::Type(argument_type) = argument else {
                        return Err(Refusal::Unsupported);
                    };
                    arguments.push(self.ty(module, argument_type, parameters)?);
                }
            }
        }
        if ty.path.leading_colon.is_none()
            && let [name] = parts.as_slice()
            && let Some(parameter) = parameters.get(name)
        {
            if !arguments.is_empty() {
                return Err(Refusal::Unsupported);
            }
            return Ok(parameter.clone());
        }
        self.named(
            module,
            &parts,
            ty.path.leading_colon.is_some(),
            &arguments,
            &mut BTreeSet::new(),
        )
    }

    fn declaration(&self, id: &Id) -> Result<Declaration<'a>, Refusal> {
        let Some(Symbol::Declaration(declaration)) = self.symbol(&id.module, &id.name)? else {
            return Err(Refusal::Unsupported);
        };
        Ok(declaration)
    }

    fn body(&self, id: &Id, template: bool) -> Result<Body, Refusal> {
        let declaration = self.declaration(id)?;
        self.attributes(&id.module, declaration.attributes(), false)?;
        let names = generic_names(declaration.generics())?;
        let values = if template {
            names
                .iter()
                .map(|name| Ty::Parameter(name.clone()))
                .collect::<Vec<_>>()
        } else {
            id.arguments.clone()
        };
        if names.len() != values.len() {
            return Err(Refusal::Unsupported);
        }
        let parameters = names.into_iter().zip(values).collect::<Parameters>();
        match declaration {
            Declaration::Struct(model) => Ok(Body::Struct(self.fields(
                &id.module,
                &model.fields,
                &parameters,
            )?)),
            Declaration::Enum(model) => {
                let mut variants = Vec::new();
                for variant in &model.variants {
                    self.attributes(&id.module, &variant.attrs, true)?;
                    variants.push(Variant {
                        name: variant.ident.to_string(),
                        fields: self.fields(&id.module, &variant.fields, &parameters)?,
                    });
                }
                Ok(Body::Enum(variants))
            }
        }
    }

    fn fields(
        &self,
        module: &str,
        fields: &syn::Fields,
        parameters: &Parameters,
    ) -> Result<Vec<Field>, Refusal> {
        let mut result = Vec::new();
        for (index, field) in fields.iter().enumerate() {
            self.attributes(module, &field.attrs, true)?;
            result.push(Field {
                name: field
                    .ident
                    .as_ref()
                    .map_or_else(|| index.to_string(), ToString::to_string),
                ty: self.ty(module, &field.ty, parameters)?,
            });
        }
        Ok(result)
    }

    fn unshadowed_prefix(&self, module: &str, name: &str) -> Result<(), Refusal> {
        // Do not evaluate cfg or chase aliases to establish a macro crate's identity.
        if self.files.contains_key(name) {
            return Err(Refusal::Unsupported);
        }
        let mut scope = module;
        loop {
            if self.symbol(scope, name)?.is_some() {
                return Err(Refusal::Unsupported);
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
                if self.symbol(module, name)?.is_some() {
                    return Err(Refusal::Unsupported);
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
                    .map_err(|_error| Refusal::Unsupported)?;
                for path in entries {
                    if path
                        .segments
                        .iter()
                        .any(|segment| !matches!(segment.arguments, syn::PathArguments::None))
                    {
                        return Err(Refusal::Unsupported);
                    }
                    let name = path
                        .segments
                        .iter()
                        .map(|segment| segment.ident.to_string())
                        .collect::<Vec<_>>()
                        .join("::");
                    if name == "auctioneer_macros::OpenRtbFieldMetadata" {
                        self.unshadowed_prefix(module, "auctioneer_macros")?;
                        continue;
                    }
                    if matches!(name.as_str(), "Serialize" | "Deserialize") {
                        let Some(Symbol::Import(target, _, true)) = self.symbol(module, &name)?
                        else {
                            return Err(Refusal::Unsupported);
                        };
                        if target != ["serde".to_owned(), name] {
                            return Err(Refusal::Unsupported);
                        }
                        self.unshadowed_prefix(module, "serde")?;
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
                    ) || self.symbol(module, &name)?.is_some()
                    {
                        return Err(Refusal::Unsupported);
                    } else {
                        // Recognized built-in derive; it cannot alter ownership fields.
                    }
                }
                continue;
            }
            return Err(Refusal::Unsupported);
        }
        Ok(())
    }
}

// Lexical filtering only; reached declarations use the stricter attribute check.
fn inert_attribute(meta: &syn::Meta) -> Result<bool, Refusal> {
    if meta.path().is_ident("cfg_attr") {
        let syn::Meta::List(list) = meta else {
            return Err(Refusal::Unsupported);
        };
        let entries = list
            .parse_args_with(Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated)
            .map_err(|_error| Refusal::Unsupported)?;
        if entries.len() < 2 {
            return Err(Refusal::Unsupported);
        }
        // Ignore the predicate's truth value, never the attributes it can enable.
        for nested in entries.iter().skip(1) {
            if !inert_attribute(nested)? {
                return Err(Refusal::Unsupported);
            }
        }
        return Ok(true);
    }
    if meta.path().is_ident("doc") || meta.path().is_ident("path") {
        return Ok(matches!(meta, syn::Meta::NameValue(value)
            if matches!(&value.value, syn::Expr::Lit(literal)
                if literal.attrs.is_empty() && matches!(&literal.lit, syn::Lit::Str(_)))));
    }
    Ok(meta.path().is_ident("cfg")
        || meta.path().is_ident("allow")
        || meta.path().is_ident("warn")
        || meta.path().is_ident("deny")
        || meta.path().is_ident("forbid")
        || meta.path().is_ident("expect")
        || meta.path().is_ident("test")
        || meta.path().is_ident("bench")
        || meta.path().is_ident("ignore")
        || meta.path().is_ident("should_panic")
        || meta.path().is_ident("inline")
        || meta.path().is_ident("cold")
        || meta.path().is_ident("must_use")
        || meta.path().is_ident("deprecated")
        || meta.path().is_ident("repr")
        || meta.path().is_ident("non_exhaustive")
        || meta.path().is_ident("track_caller")
        || meta.path().is_ident("automatically_derived"))
}

fn flatten_use(
    tree: &syn::UseTree,
    prefix: &[String],
    entries: &mut Vec<(String, Vec<String>)>,
) -> Result<(), Refusal> {
    match tree {
        syn::UseTree::Path(path) => {
            let mut next = prefix.to_vec();
            next.push(path.ident.to_string());
            flatten_use(&path.tree, &next, entries)?;
        }
        syn::UseTree::Name(name) => {
            let mut path = prefix.to_vec();
            if name.ident != "self" {
                path.push(name.ident.to_string());
            }
            let alias = path.last().ok_or(Refusal::Unsupported)?.clone();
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
                flatten_use(child, prefix, entries)?;
            }
        }
        syn::UseTree::Glob(_) => return Err(Refusal::Unsupported),
    }
    Ok(())
}

fn absolute_path(module: &str, parts: &[String], absolute: bool) -> Result<String, Refusal> {
    let (first, rest) = parts.split_first().ok_or(Refusal::Unsupported)?;
    let scope = module
        .split("::")
        .map(ToOwned::to_owned)
        .collect::<Vec<_>>();
    let root = scope.first().ok_or(Refusal::Unsupported)?.clone();
    if absolute {
        if matches!(first.as_str(), "crate" | "self" | "super") {
            return Err(Refusal::Unsupported);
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
                return Err(Refusal::Unsupported);
            }
            parent.pop();
            tail = remaining;
        }
        return Ok([parent.as_slice(), tail].concat().join("::"));
    }
    Ok(parts.join("::"))
}

fn generic_names(generics: &syn::Generics) -> Result<Vec<String>, Refusal> {
    if generics.where_clause.is_some() {
        return Err(Refusal::Unsupported);
    }
    let mut names = Vec::new();
    for generic in &generics.params {
        let syn::GenericParam::Type(parameter) = generic else {
            return Err(Refusal::Unsupported);
        };
        if !parameter.bounds.is_empty()
            || parameter.default.is_some()
            || !parameter.attrs.is_empty()
        {
            return Err(Refusal::Unsupported);
        }
        let name = parameter.ident.to_string();
        if names.contains(&name) {
            return Err(Refusal::Unsupported);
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

fn external(name: &'static str, arguments: &[Ty]) -> Result<Ty, Refusal> {
    let count = match name {
        "std::boxed::Box" | "std::vec::Vec" | "core::option::Option" => 1,
        "std::collections::BTreeMap" | "serde_json::Map" => 2,
        _ => 0,
    };
    if arguments.len() != count {
        return Err(Refusal::Unsupported);
    }
    if name == "serde_json::Map"
        && arguments
            != [
                Ty::External("std::string::String", Vec::new()),
                Ty::External("serde_json::Value", Vec::new()),
            ]
    {
        return Err(Refusal::Unsupported);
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
        return Err(Refusal::Unsupported);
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
        return Err(Refusal::Unsupported);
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
    Registry::new(sources)?.ty(module, ty, &Parameters::new())
}

pub(super) fn derive(sources: &[SourceModule<'_>], roots: &[Root<'_>]) -> Result<Graph, Refusal> {
    let registry = Registry::new(sources)?;
    if roots.is_empty() {
        return Err(Refusal::Unsupported);
    }
    let mut result = Graph {
        roots: Vec::new(),
        nodes: BTreeMap::new(),
    };
    let mut templates = BTreeSet::new();
    for root in roots {
        let Ty::Own(id) = registry.named(
            root.module,
            &[root.name.to_owned()],
            false,
            &[],
            &mut BTreeSet::new(),
        )?
        else {
            return Err(Refusal::Unsupported);
        };
        check_templates(&registry, &id, &mut BTreeSet::new(), &mut templates)?;
        expand(&registry, &id, &mut result.nodes, &mut BTreeSet::new())?;
        result.roots.push(id);
    }
    Ok(result)
}
