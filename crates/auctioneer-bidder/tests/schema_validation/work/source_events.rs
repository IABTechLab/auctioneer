//! Finite executable-source event coefficients, never transitive helper costs.
//! Owners supply source-checked scalar/tag facts and global region populations.
//! Branch alternatives add conservatively; callback/loop bodies are separate
//! regions and are never executed once merely because their syntax is present.

use super::super::operations::{self, model::Decisions, source_syntax::tokens};
use crate::schema_residency::literal_required_source;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::schema_validation) struct Site {
    pub function: String,
    pub lexical: Vec<usize>,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::schema_validation) enum Population {
    Function(String),
    Callback(Site),
    LoopBody(Site),
    LoopTest(Site),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum TestProfile {
    Boolean,
    Scalar,
    FixedTag,
    Helper(String),
}

#[derive(Default)]
pub(in crate::schema_validation) struct Profiles {
    pub tests: BTreeMap<String, TestProfile>,
    // Only original literal dispatch matches selected by the adapter below.
    // Their byte comparisons still require a separate R1 owner.
    pub literal_matches: BTreeSet<String>,
    pub compile_time_booleans: BTreeSet<String>,
    pub selected_blocks: BTreeSet<String>,
    pub fixed_parameters: BTreeSet<String>,
    pub literal_byte_buffers: BTreeSet<String>,
    pub loop_dispatch_coverage: BTreeMap<String, String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum Rule {
    Entry,
    Binding,
    Value,
    Place,
    Borrow,
    Call,
    ClosureCreation,
    Branch,
    ShortCircuit,
    Comparison,
    Discriminant,
    Pattern,
    Guard,
    Propagation,
    Exit,
    Assignment,
    Construction,
    LoopDispatch,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct Event {
    pub site: Site,
    pub expression: String,
    pub population: Population,
    pub rule: Rule,
    pub units: [u64; 3],
    pub covered_by: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct Region {
    pub population: Population,
    pub expression: String,
    pub parent: Option<Population>,
    pub own: [u64; 3],
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct Plan {
    pub events: Vec<Event>,
    pub regions: Vec<Region>,
    // These source call/loop entries still need their actual external effects.
    pub opaque_entries: Vec<Site>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum Refusal {
    Syntax(Site),
    TestProfile(Site),
    MissingPopulation(Population),
    PopulationRoster,
    Overflow,
}

impl Plan {
    pub(in crate::schema_validation) fn own_work(
        &self,
        populations: &BTreeMap<Population, u64>,
    ) -> Result<operations::WorkLedger, Refusal> {
        // Validate the full region roster, including zero-entry functions.
        if populations.len() != self.regions.len() {
            return Err(Refusal::PopulationRoster);
        }
        let mut total = [0_u64; 3];
        for region in &self.regions {
            let entries = *populations
                .get(&region.population)
                .ok_or_else(|| Refusal::MissingPopulation(region.population.clone()))?;
            for (target, coefficient) in total.iter_mut().zip(region.own) {
                *target = target
                    .checked_add(coefficient.checked_mul(entries).ok_or(Refusal::Overflow)?)
                    .ok_or(Refusal::Overflow)?;
            }
        }
        let [source, control, scalar] = total;
        Ok(operations::WorkLedger::own_source(source, control, scalar))
    }
}

struct Walker<'a> {
    profiles: &'a Profiles,
    plan: Plan,
    function: &'a str,
}

pub(in crate::schema_validation) fn inspect<'a>(
    function: &str,
    statements: impl IntoIterator<Item = (usize, &'a syn::Stmt)>,
    profiles: &Profiles,
) -> Result<Plan, Refusal> {
    let root = Population::Function(function.to_owned());
    let mut walker = Walker {
        profiles,
        function,
        plan: Plan {
            events: Vec::new(),
            regions: Vec::new(),
            opaque_entries: Vec::new(),
        },
    };
    walker.region(root.clone(), "function entry".into(), None)?;
    walker.event(&[], &root, Rule::Entry, "", [1, 0, 0], None)?;
    for (ordinal, statement) in statements {
        walker.statement(statement, &[ordinal], &root)?;
    }
    Ok(walker.plan)
}

fn child(path: &[usize], ordinal: usize) -> Vec<usize> {
    let mut next = path.to_vec();
    next.push(ordinal);
    next
}

// Reuse the existing walker for the captured dispatcher/forwarder bodies.
// Literal patterns are permitted only at the selected whole root match;
// all other unprofiled tests/guards/loops still refuse.
pub(in crate::schema_validation) fn inspect_dispatcher_function(
    function: &syn::ItemFn,
) -> Result<Plan, Refusal> {
    let mut profiles = Profiles::default();
    if let [syn::Stmt::Expr(syn::Expr::Match(choice), None)] = function.block.stmts.as_slice() {
        profiles.literal_matches.insert(tokens(choice));
    }
    inspect(
        &function.sig.ident.to_string(),
        function.block.stmts.iter().enumerate(),
        &profiles,
    )
}

fn literal_pattern_tests(pattern: &syn::Pat) -> Option<u64> {
    if let syn::Pat::Lit(literal) = pattern
        && literal.attrs.is_empty()
        && matches!(literal.lit, syn::Lit::Str(_))
    {
        Some(1)
    } else if let syn::Pat::Or(choices) = pattern
        && choices.attrs.is_empty()
        && choices.leading_vert.is_none()
        && !choices.cases.is_empty()
    {
        choices.cases.iter().try_fold(0_u64, |total, choice| {
            total.checked_add(literal_pattern_tests(choice)?)
        })
    } else if let syn::Pat::Wild(wild) = pattern
        && wild.attrs.is_empty()
    {
        Some(0)
    } else {
        None
    }
}

// Direct original-source rule, not an expansion or synthetic match arms.
// S=4: entry, predicate, discriminant and selector value. C is the number
// of literal alternatives, P=0 here; R1 owns their byte comparisons.
pub(in crate::schema_validation) fn inspect_literal_required(
    identity: &str,
    function: &syn::ItemFn,
    expected: &BTreeSet<String>,
) -> Result<Plan, Refusal> {
    let fail = || {
        Refusal::Syntax(Site {
            function: identity.to_owned(),
            lexical: vec![0],
        })
    };
    let (selector, pattern, names) = literal_required_source(function).map_err(|_error| fail())?;
    let tests = literal_pattern_tests(&pattern).ok_or_else(fail)?;
    if names.len() != expected.len()
        || names.iter().cloned().collect::<BTreeSet<_>>() != *expected
        || u64::try_from(names.len()).map_err(|_error| fail())? != tests
    {
        return Err(fail());
    }
    let [syn::Stmt::Expr(expression, None)] = function.block.stmts.as_slice() else {
        return Err(fail());
    };
    let profiles = Profiles::default();
    let root = Population::Function(identity.to_owned());
    let mut walker = Walker {
        profiles: &profiles,
        function: identity,
        plan: Plan {
            events: Vec::new(),
            regions: Vec::new(),
            opaque_entries: Vec::new(),
        },
    };
    walker.region(root.clone(), "function entry".into(), None)?;
    walker.event(&[], &root, Rule::Entry, "", [1, 0, 0], None)?;
    walker.event(
        &[0],
        &root,
        Rule::Branch,
        &tokens(expression),
        [1, 0, 0],
        None,
    )?;
    walker.event(
        &[0, 0],
        &root,
        Rule::Discriminant,
        &tokens(&selector),
        [1, 0, 0],
        None,
    )?;
    walker.event(
        &[0, 0, 0],
        &root,
        Rule::Value,
        &tokens(&selector),
        [1, 0, 0],
        None,
    )?;
    walker.event(
        &[0, 1],
        &root,
        Rule::Pattern,
        &tokens(&pattern),
        [0, tests, 0],
        None,
    )?;
    Ok(walker.plan)
}

#[cfg(test)]
pub(in crate::schema_validation) fn assert_literal_required_controls() {
    let original: syn::ItemFn = syn::parse_quote! {
        pub(super) fn native_required(name: &str) -> bool { matches!(name, "a" | "\u{00e9}") }
    };
    let names = BTreeSet::from(["a".to_owned(), "\u{00e9}".to_owned()]);
    let plan = inspect_literal_required("generated::native_required", &original, &names).unwrap();
    assert_eq!(plan.regions.len(), 1);
    assert_eq!(plan.regions.first().unwrap().own, [4, 2, 0]);
    assert_eq!(plan.events.len(), 5);
    assert!(plan.opaque_entries.is_empty());
    let (_, _, decoded) = literal_required_source(&original).unwrap();
    assert_eq!(decoded.iter().map(String::len).collect::<Vec<_>>(), [1, 2]);
    assert_eq!(
        plan.own_work(&BTreeMap::from([(
            Population::Function("generated::native_required".to_owned()),
            0,
        )]))
        .unwrap(),
        operations::WorkLedger::own_source(0, 0, 0)
    );
    for expression in [
        syn::parse_quote!(matches!(name, "a" if side_effect())),
        syn::parse_quote!(matches!(other, "a" | "\u{00e9}")),
        syn::parse_quote!(matches!(observe(), "a")),
        syn::parse_quote!(matches!(name, Some("a"))),
        syn::parse_quote!(matches!(name, "a", extra())),
        syn::parse_quote!(matches!(name, "a" || "\u{00e9}")),
        syn::parse_quote!(matches!(name, "a" | 7)),
    ] {
        let mut changed = original.clone();
        changed.block.stmts = vec![syn::Stmt::Expr(expression, None)];
        assert_ne!(tokens(&changed), tokens(&original));
        assert_eq!(
            inspect_literal_required("generated::native_required", &changed, &names),
            Err(Refusal::Syntax(Site {
                function: "generated::native_required".to_owned(),
                lexical: vec![0],
            }))
        );
    }
    let wrong_names = BTreeSet::from(["wrong".to_owned()]);
    assert_eq!(
        inspect_literal_required("generated::native_required", &original, &wrong_names),
        Err(Refusal::Syntax(Site {
            function: "generated::native_required".to_owned(),
            lexical: vec![0],
        }))
    );
}

impl Walker<'_> {
    fn site(&self, lexical: &[usize]) -> Site {
        Site {
            function: self.function.to_owned(),
            lexical: lexical.to_vec(),
        }
    }

    fn region(
        &mut self,
        population: Population,
        expression: String,
        parent: Option<Population>,
    ) -> Result<(), Refusal> {
        if self
            .plan
            .regions
            .iter()
            .any(|region| region.population == population)
        {
            return Err(Refusal::PopulationRoster);
        }
        self.plan.regions.push(Region {
            population,
            expression,
            parent,
            own: [0; 3],
        });
        Ok(())
    }

    fn event(
        &mut self,
        path: &[usize],
        population: &Population,
        rule: Rule,
        expression: &str,
        units: [u64; 3],
        covered_by: Option<String>,
    ) -> Result<(), Refusal> {
        if covered_by.is_none() {
            let region = self
                .plan
                .regions
                .iter_mut()
                .find(|region| region.population == *population)
                .ok_or(Refusal::PopulationRoster)?;
            for (coefficient, unit) in region.own.iter_mut().zip(units) {
                *coefficient = coefficient.checked_add(unit).ok_or(Refusal::Overflow)?;
            }
        }
        self.plan.events.push(Event {
            site: self.site(path),
            expression: expression.to_owned(),
            population: population.clone(),
            rule,
            units,
            covered_by,
        });
        Ok(())
    }

    fn block(
        &mut self,
        block: &syn::Block,
        path: &[usize],
        region: &Population,
    ) -> Result<(), Refusal> {
        self.event(path, region, Rule::Entry, &tokens(block), [1, 0, 0], None)?;
        for (ordinal, statement) in block.stmts.iter().enumerate() {
            self.statement(statement, &child(path, ordinal), region)?;
        }
        Ok(())
    }

    fn statement(
        &mut self,
        statement: &syn::Stmt,
        path: &[usize],
        region: &Population,
    ) -> Result<(), Refusal> {
        match statement {
            syn::Stmt::Local(local) if local.attrs.is_empty() && irrefutable(&local.pat) => {
                let initializer = local
                    .init
                    .as_ref()
                    .ok_or_else(|| Refusal::Syntax(self.site(path)))?;
                if initializer.diverge.is_some() {
                    return Err(Refusal::Syntax(self.site(path)));
                }
                self.event(path, region, Rule::Binding, &tokens(local), [1, 0, 0], None)?;
                self.expression(&initializer.expr, &child(path, 0), region)
            }
            syn::Stmt::Expr(expression, _) => self.expression(expression, path, region),
            syn::Stmt::Local(_) | syn::Stmt::Item(_) | syn::Stmt::Macro(_) => {
                Err(Refusal::Syntax(self.site(path)))
            }
        }
    }

    fn expression(
        &mut self,
        expression: &syn::Expr,
        path: &[usize],
        region: &Population,
    ) -> Result<(), Refusal> {
        let source = tokens(expression);
        match expression {
            syn::Expr::Paren(value) if value.attrs.is_empty() => {
                self.expression(&value.expr, &child(path, 0), region)
            }
            syn::Expr::Group(value) if value.attrs.is_empty() => {
                self.expression(&value.expr, &child(path, 0), region)
            }
            syn::Expr::Block(value)
                if (value.attrs.is_empty() || self.profiles.selected_blocks.contains(&source))
                    && value.label.is_none() =>
            {
                self.block(&value.block, path, region)
            }
            syn::Expr::Binary(value) if value.attrs.is_empty() => self.binary(value, path, region),
            syn::Expr::If(value) if value.attrs.is_empty() => self.branch(value, path, region),
            syn::Expr::Match(value) if value.attrs.is_empty() => self.choice(value, path, region),
            syn::Expr::Closure(value) if value.attrs.is_empty() => {
                self.callback(value, path, region)
            }
            syn::Expr::Repeat(value)
                if value.attrs.is_empty()
                    && self.profiles.literal_byte_buffers.contains(&source) =>
            {
                self.event(path, region, Rule::Construction, &source, [1, 0, 0], None)?;
                self.expression(&value.expr, &child(path, 0), region)?;
                self.expression(&value.len, &child(path, 1), region)
            }
            syn::Expr::Try(value) if value.attrs.is_empty() => {
                self.propagation(value, path, region)
            }
            syn::Expr::ForLoop(value) if value.attrs.is_empty() && value.label.is_none() => {
                self.iteration(value, path, region)
            }
            syn::Expr::Array(_)
            | syn::Expr::Assign(_)
            | syn::Expr::Async(_)
            | syn::Expr::Await(_)
            | syn::Expr::Binary(_)
            | syn::Expr::Block(_)
            | syn::Expr::Break(_)
            | syn::Expr::Call(_)
            | syn::Expr::Cast(_)
            | syn::Expr::Closure(_)
            | syn::Expr::Const(_)
            | syn::Expr::Continue(_)
            | syn::Expr::Field(_)
            | syn::Expr::ForLoop(_)
            | syn::Expr::Group(_)
            | syn::Expr::If(_)
            | syn::Expr::Index(_)
            | syn::Expr::Infer(_)
            | syn::Expr::Let(_)
            | syn::Expr::Lit(_)
            | syn::Expr::Loop(_)
            | syn::Expr::Macro(_)
            | syn::Expr::Match(_)
            | syn::Expr::MethodCall(_)
            | syn::Expr::Paren(_)
            | syn::Expr::Path(_)
            | syn::Expr::Range(_)
            | syn::Expr::RawAddr(_)
            | syn::Expr::Reference(_)
            | syn::Expr::Repeat(_)
            | syn::Expr::Return(_)
            | syn::Expr::Struct(_)
            | syn::Expr::Try(_)
            | syn::Expr::TryBlock(_)
            | syn::Expr::Tuple(_)
            | syn::Expr::Unary(_)
            | syn::Expr::Unsafe(_)
            | syn::Expr::Verbatim(_)
            | syn::Expr::While(_)
            | syn::Expr::Yield(_) => self.simple_expression(expression, path, region),
            _ => Err(Refusal::Syntax(self.site(path))),
        }
    }

    fn simple_expression(
        &mut self,
        expression: &syn::Expr,
        path: &[usize],
        region: &Population,
    ) -> Result<(), Refusal> {
        let source = tokens(expression);
        match expression {
            syn::Expr::Path(value) if value.attrs.is_empty() && value.qself.is_none() => {
                self.event(path, region, Rule::Value, &source, [1, 0, 0], None)
            }
            syn::Expr::Lit(value)
                if value.attrs.is_empty()
                    && matches!(
                        value.lit,
                        syn::Lit::Bool(_) | syn::Lit::Int(_) | syn::Lit::Str(_)
                    ) =>
            {
                self.event(path, region, Rule::Value, &source, [1, 0, 0], None)
            }
            syn::Expr::Reference(value) if value.attrs.is_empty() => {
                self.event(path, region, Rule::Borrow, &source, [1, 0, 0], None)?;
                self.expression(&value.expr, &child(path, 0), region)
            }
            syn::Expr::Field(value) if value.attrs.is_empty() => {
                self.event(path, region, Rule::Place, &source, [1, 0, 0], None)?;
                self.expression(&value.base, &child(path, 0), region)
            }
            syn::Expr::Unary(value)
                if value.attrs.is_empty() && matches!(value.op, syn::UnOp::Not(_)) =>
            {
                self.require(&source, path, &TestProfile::Boolean)?;
                self.event(path, region, Rule::Value, &source, [1, 0, 0], None)?;
                self.expression(&value.expr, &child(path, 0), region)
            }
            syn::Expr::Call(value) if value.attrs.is_empty() => self.call(value, path, region),
            syn::Expr::MethodCall(value) if value.attrs.is_empty() => {
                self.method(value, path, region)
            }
            syn::Expr::Macro(value)
                if value.attrs.is_empty()
                    && self.profiles.compile_time_booleans.contains(&source) =>
            {
                self.event(path, region, Rule::Value, &source, [1, 0, 0], None)
            }

            syn::Expr::Array(_)
            | syn::Expr::Assign(_)
            | syn::Expr::Async(_)
            | syn::Expr::Await(_)
            | syn::Expr::Binary(_)
            | syn::Expr::Block(_)
            | syn::Expr::Break(_)
            | syn::Expr::Call(_)
            | syn::Expr::Cast(_)
            | syn::Expr::Closure(_)
            | syn::Expr::Const(_)
            | syn::Expr::Continue(_)
            | syn::Expr::Field(_)
            | syn::Expr::ForLoop(_)
            | syn::Expr::Group(_)
            | syn::Expr::If(_)
            | syn::Expr::Index(_)
            | syn::Expr::Infer(_)
            | syn::Expr::Let(_)
            | syn::Expr::Lit(_)
            | syn::Expr::Loop(_)
            | syn::Expr::Macro(_)
            | syn::Expr::Match(_)
            | syn::Expr::MethodCall(_)
            | syn::Expr::Paren(_)
            | syn::Expr::Path(_)
            | syn::Expr::Range(_)
            | syn::Expr::RawAddr(_)
            | syn::Expr::Reference(_)
            | syn::Expr::Repeat(_)
            | syn::Expr::Return(_)
            | syn::Expr::Struct(_)
            | syn::Expr::Try(_)
            | syn::Expr::TryBlock(_)
            | syn::Expr::Tuple(_)
            | syn::Expr::Unary(_)
            | syn::Expr::Unsafe(_)
            | syn::Expr::Verbatim(_)
            | syn::Expr::While(_)
            | syn::Expr::Yield(_) => self.compound_expression(expression, path, region),
            _ => Err(Refusal::Syntax(self.site(path))),
        }
    }

    fn compound_expression(
        &mut self,
        expression: &syn::Expr,
        path: &[usize],
        region: &Population,
    ) -> Result<(), Refusal> {
        let source = tokens(expression);
        match expression {
            syn::Expr::Return(value) if value.attrs.is_empty() => {
                self.event(path, region, Rule::Exit, &source, [1, 0, 0], None)?;
                if let Some(result) = &value.expr {
                    self.expression(result, &child(path, 0), region)?;
                }
                Ok(())
            }
            syn::Expr::Assign(value) if value.attrs.is_empty() => {
                self.event(path, region, Rule::Assignment, &source, [1, 0, 0], None)?;
                self.expression(&value.left, &child(path, 0), region)?;
                self.expression(&value.right, &child(path, 1), region)
            }
            syn::Expr::Struct(value) if value.attrs.is_empty() && value.rest.is_none() => {
                self.event(path, region, Rule::Construction, &source, [1, 0, 0], None)?;
                for (ordinal, field) in value.fields.iter().enumerate() {
                    if !field.attrs.is_empty() {
                        return Err(Refusal::Syntax(self.site(path)));
                    }
                    self.expression(&field.expr, &child(path, ordinal), region)?;
                }
                Ok(())
            }
            syn::Expr::Tuple(value) if value.attrs.is_empty() => {
                self.event(path, region, Rule::Value, &source, [1, 0, 0], None)?;
                for (ordinal, item) in value.elems.iter().enumerate() {
                    self.expression(item, &child(path, ordinal), region)?;
                }
                Ok(())
            }
            syn::Expr::Array(_)
            | syn::Expr::Assign(_)
            | syn::Expr::Async(_)
            | syn::Expr::Await(_)
            | syn::Expr::Binary(_)
            | syn::Expr::Block(_)
            | syn::Expr::Break(_)
            | syn::Expr::Call(_)
            | syn::Expr::Cast(_)
            | syn::Expr::Closure(_)
            | syn::Expr::Const(_)
            | syn::Expr::Continue(_)
            | syn::Expr::Field(_)
            | syn::Expr::ForLoop(_)
            | syn::Expr::Group(_)
            | syn::Expr::If(_)
            | syn::Expr::Index(_)
            | syn::Expr::Infer(_)
            | syn::Expr::Let(_)
            | syn::Expr::Lit(_)
            | syn::Expr::Loop(_)
            | syn::Expr::Macro(_)
            | syn::Expr::Match(_)
            | syn::Expr::MethodCall(_)
            | syn::Expr::Paren(_)
            | syn::Expr::Path(_)
            | syn::Expr::Range(_)
            | syn::Expr::RawAddr(_)
            | syn::Expr::Reference(_)
            | syn::Expr::Repeat(_)
            | syn::Expr::Return(_)
            | syn::Expr::Struct(_)
            | syn::Expr::Try(_)
            | syn::Expr::TryBlock(_)
            | syn::Expr::Tuple(_)
            | syn::Expr::Unary(_)
            | syn::Expr::Unsafe(_)
            | syn::Expr::Verbatim(_)
            | syn::Expr::While(_)
            | syn::Expr::Yield(_)
            | _ => Err(Refusal::Syntax(self.site(path))),
        }
    }

    fn require(
        &self,
        expression: &str,
        path: &[usize],
        required: &TestProfile,
    ) -> Result<(), Refusal> {
        if self.profiles.tests.get(expression) == Some(required) {
            Ok(())
        } else {
            Err(Refusal::TestProfile(self.site(path)))
        }
    }

    fn binary(
        &mut self,
        value: &syn::ExprBinary,
        path: &[usize],
        region: &Population,
    ) -> Result<(), Refusal> {
        let source = tokens(value);
        self.event(path, region, Rule::Value, &source, [1, 0, 0], None)?;
        match value.op {
            syn::BinOp::And(_) | syn::BinOp::Or(_) => {
                self.require(&source, path, &TestProfile::Boolean)?;
                self.event(path, region, Rule::ShortCircuit, &source, [0, 2, 0], None)?;
            }
            syn::BinOp::Eq(_)
            | syn::BinOp::Ne(_)
            | syn::BinOp::Lt(_)
            | syn::BinOp::Le(_)
            | syn::BinOp::Gt(_)
            | syn::BinOp::Ge(_) => {
                let owner = match self.profiles.tests.get(&source) {
                    Some(TestProfile::Scalar) => None,
                    Some(TestProfile::Helper(identity)) => Some(identity.clone()),
                    Some(TestProfile::Boolean | TestProfile::FixedTag) | None => {
                        return Err(Refusal::TestProfile(self.site(path)));
                    }
                };
                self.event(path, region, Rule::Comparison, &source, [0, 0, 1], owner)?;
            }
            syn::BinOp::Add(_)
            | syn::BinOp::Sub(_)
            | syn::BinOp::Mul(_)
            | syn::BinOp::Div(_)
            | syn::BinOp::Rem(_)
            | syn::BinOp::BitXor(_)
            | syn::BinOp::BitAnd(_)
            | syn::BinOp::BitOr(_)
            | syn::BinOp::Shl(_)
            | syn::BinOp::Shr(_)
            | syn::BinOp::AddAssign(_)
            | syn::BinOp::SubAssign(_)
            | syn::BinOp::MulAssign(_)
            | syn::BinOp::DivAssign(_)
            | syn::BinOp::RemAssign(_)
            | syn::BinOp::BitXorAssign(_)
            | syn::BinOp::BitAndAssign(_)
            | syn::BinOp::BitOrAssign(_)
            | syn::BinOp::ShlAssign(_)
            | syn::BinOp::ShrAssign(_)
            | _ => return Err(Refusal::Syntax(self.site(path))),
        }
        self.expression(&value.left, &child(path, 0), region)?;
        self.expression(&value.right, &child(path, 1), region)
    }

    fn branch(
        &mut self,
        value: &syn::ExprIf,
        path: &[usize],
        region: &Population,
    ) -> Result<(), Refusal> {
        self.event(path, region, Rule::Branch, &tokens(value), [1, 1, 0], None)?;
        self.expression(&value.cond, &child(path, 0), region)?;
        self.block(&value.then_branch, &child(path, 1), region)?;
        if let Some((_, otherwise)) = &value.else_branch {
            self.expression(otherwise, &child(path, 2), region)?;
        } else {
            self.event(
                &child(path, 2),
                region,
                Rule::Value,
                "implicit unit",
                [1, 0, 0],
                None,
            )?;
        }
        Ok(())
    }

    fn choice(
        &mut self,
        value: &syn::ExprMatch,
        path: &[usize],
        region: &Population,
    ) -> Result<(), Refusal> {
        let literal = self.profiles.literal_matches.contains(&tokens(value));
        if !literal {
            self.require(&tokens(value), path, &TestProfile::FixedTag)?;
        }
        self.event(path, region, Rule::Branch, &tokens(value), [1, 0, 0], None)?;
        self.event(
            &child(path, 0),
            region,
            Rule::Discriminant,
            &tokens(&value.expr),
            [1, 0, u64::from(!literal)],
            None,
        )?;
        self.expression(&value.expr, &child(&child(path, 0), 0), region)?;
        let mut first = true;
        for (ordinal, arm) in value.arms.iter().enumerate() {
            let (source_pattern, source_guard) = if let syn::Pat::Guard(guard) = &arm.pat {
                (guard.pat.as_ref(), Some(guard.guard.as_ref()))
            } else {
                (&arm.pat, None)
            };
            if !arm.attrs.is_empty()
                || (source_guard.is_some() && matches!(source_pattern, syn::Pat::Or(_)))
            {
                return Err(Refusal::Syntax(self.site(path)));
            }
            let tests = if literal {
                if source_guard.is_some() {
                    return Err(Refusal::Syntax(self.site(path)));
                }
                literal_pattern_tests(source_pattern)
            } else {
                pattern_tests(source_pattern)
            }
            .ok_or_else(|| Refusal::Syntax(self.site(path)))?;
            let scalar = if literal {
                0
            } else if first && tests != 0 {
                first = false;
                tests.checked_sub(1).ok_or(Refusal::Overflow)?
            } else {
                tests
            };
            let arm_path = child(path, ordinal.checked_add(1).ok_or(Refusal::Overflow)?);
            self.event(
                &arm_path,
                region,
                Rule::Pattern,
                &tokens(source_pattern),
                [0, tests, scalar],
                None,
            )?;
            if let Some(guard) = source_guard {
                self.event(
                    &arm_path,
                    region,
                    Rule::Guard,
                    &tokens(guard),
                    [0, 1, 0],
                    None,
                )?;
                self.expression(guard, &child(&arm_path, 0), region)?;
            }
            self.expression(&arm.body, &child(&arm_path, 1), region)?;
        }
        Ok(())
    }

    fn call(
        &mut self,
        value: &syn::ExprCall,
        path: &[usize],
        region: &Population,
    ) -> Result<(), Refusal> {
        if !matches!(value.func.as_ref(), syn::Expr::Path(function) if function.qself.is_none()) {
            return Err(Refusal::Syntax(self.site(path)));
        }
        self.event(path, region, Rule::Call, &tokens(value), [1, 0, 0], None)?;
        self.plan.opaque_entries.push(self.site(path));
        for (ordinal, argument) in value.args.iter().enumerate() {
            self.expression(argument, &child(path, ordinal), region)?;
        }
        Ok(())
    }

    fn method(
        &mut self,
        value: &syn::ExprMethodCall,
        path: &[usize],
        region: &Population,
    ) -> Result<(), Refusal> {
        self.event(path, region, Rule::Call, &tokens(value), [1, 0, 0], None)?;
        self.plan.opaque_entries.push(self.site(path));
        self.expression(&value.receiver, &child(path, 0), region)?;
        for (ordinal, argument) in value.args.iter().enumerate() {
            self.expression(
                argument,
                &child(path, ordinal.checked_add(1).ok_or(Refusal::Overflow)?),
                region,
            )?;
        }
        Ok(())
    }

    fn callback(
        &mut self,
        value: &syn::ExprClosure,
        path: &[usize],
        parent: &Population,
    ) -> Result<(), Refusal> {
        if value.asyncness.is_some()
            || value.constness.is_some()
            || (value.inputs.iter().any(|pattern| !irrefutable(pattern))
                && !self.profiles.fixed_parameters.contains(&tokens(value)))
        {
            return Err(Refusal::Syntax(self.site(path)));
        }
        self.event(
            path,
            parent,
            Rule::ClosureCreation,
            &tokens(value),
            [1, 0, 0],
            None,
        )?;
        let region = Population::Callback(self.site(path));
        self.region(region.clone(), tokens(value), Some(parent.clone()))?;
        self.expression(&value.body, &child(path, 0), &region)
    }

    fn propagation(
        &mut self,
        value: &syn::ExprTry,
        path: &[usize],
        region: &Population,
    ) -> Result<(), Refusal> {
        let source = tokens(value);
        self.event(path, region, Rule::Propagation, &source, [1, 0, 0], None)?;
        let owner = match self.profiles.tests.get(&source) {
            Some(TestProfile::Helper(identity)) => Some(identity.clone()),
            Some(TestProfile::Boolean | TestProfile::Scalar | TestProfile::FixedTag) => {
                return Err(Refusal::TestProfile(self.site(path)));
            }
            None => None,
        };
        let decision = Decisions::OPTION_TRY;
        self.event(
            path,
            region,
            Rule::Propagation,
            &source,
            [
                0,
                u64::try_from(decision.controls).map_err(|_error| Refusal::Overflow)?,
                u64::try_from(decision.scalar_tests).map_err(|_error| Refusal::Overflow)?,
            ],
            owner,
        )?;
        self.expression(&value.expr, &child(path, 0), region)
    }

    fn iteration(
        &mut self,
        value: &syn::ExprForLoop,
        path: &[usize],
        parent: &Population,
    ) -> Result<(), Refusal> {
        if !irrefutable(&value.pat) {
            return Err(Refusal::Syntax(self.site(path)));
        }
        self.event(
            path,
            parent,
            Rule::LoopDispatch,
            &tokens(value),
            [1, 0, 0],
            None,
        )?;
        self.expression(&value.expr, &child(path, 0), parent)?;
        let tests = Population::LoopTest(self.site(path));
        self.region(tests.clone(), tokens(value), Some(parent.clone()))?;
        self.event(
            path,
            &tests,
            Rule::LoopDispatch,
            "for dispatch",
            [0, 1, 0],
            self.profiles
                .loop_dispatch_coverage
                .get(&tokens(value))
                .cloned(),
        )?;
        let body = Population::LoopBody(self.site(path));
        self.region(body.clone(), tokens(&value.body), Some(parent.clone()))?;
        self.plan.opaque_entries.push(self.site(path));
        self.block(&value.body, &child(path, 1), &body)
    }
}

fn irrefutable(pattern: &syn::Pat) -> bool {
    match pattern {
        syn::Pat::Wild(value) => value.attrs.is_empty(),
        syn::Pat::Ident(value) => value.attrs.is_empty() && value.subpat.is_none(),
        syn::Pat::Tuple(value) => value.attrs.is_empty() && value.elems.iter().all(irrefutable),
        syn::Pat::Type(value) => value.attrs.is_empty() && irrefutable(&value.pat),
        syn::Pat::Const(_)
        | syn::Pat::Guard(_)
        | syn::Pat::Lit(_)
        | syn::Pat::Macro(_)
        | syn::Pat::Or(_)
        | syn::Pat::Paren(_)
        | syn::Pat::Path(_)
        | syn::Pat::Range(_)
        | syn::Pat::Reference(_)
        | syn::Pat::Rest(_)
        | syn::Pat::Slice(_)
        | syn::Pat::Struct(_)
        | syn::Pat::TupleStruct(_)
        | syn::Pat::Verbatim(_)
        | _ => false,
    }
}

fn pattern_tests(pattern: &syn::Pat) -> Option<u64> {
    match pattern {
        syn::Pat::Wild(_) | syn::Pat::Ident(_) | syn::Pat::Tuple(_) if irrefutable(pattern) => {
            Some(0)
        }
        syn::Pat::Path(value) if value.attrs.is_empty() && value.qself.is_none() => Some(1),
        syn::Pat::TupleStruct(value)
            if value.attrs.is_empty() && value.elems.iter().all(irrefutable) =>
        {
            Some(1)
        }
        syn::Pat::Or(value) if value.attrs.is_empty() => value
            .cases
            .iter()
            .try_fold(0_u64, |sum, case| sum.checked_add(pattern_tests(case)?)),
        syn::Pat::Const(_)
        | syn::Pat::Guard(_)
        | syn::Pat::Ident(_)
        | syn::Pat::Lit(_)
        | syn::Pat::Macro(_)
        | syn::Pat::Or(_)
        | syn::Pat::Paren(_)
        | syn::Pat::Path(_)
        | syn::Pat::Range(_)
        | syn::Pat::Reference(_)
        | syn::Pat::Rest(_)
        | syn::Pat::Slice(_)
        | syn::Pat::Struct(_)
        | syn::Pat::Tuple(_)
        | syn::Pat::TupleStruct(_)
        | syn::Pat::Type(_)
        | syn::Pat::Verbatim(_)
        | syn::Pat::Wild(_)
        | _ => None,
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::{Population, Profiles, Refusal, TestProfile, inspect};
    use crate::schema_validation::operations::source_syntax::tokens;
    use std::collections::BTreeMap;

    pub(in crate::schema_validation::work) fn assert_finite_event_rules() {
        let branch: syn::Block = syn::parse_quote!({
            let x = 1_u64;
            if x == 2 {
                return 3;
            }
            4
        });
        let comparison: syn::Expr = syn::parse_quote!(x == 2);
        let mut profiles = Profiles::default();
        profiles
            .tests
            .insert(tokens(&comparison), TestProfile::Scalar);
        let plan = inspect("fake_branch", branch.stmts.iter().enumerate(), &profiles).unwrap();
        for (entries, expected) in [(1, [12, 1, 1]), (3, [36, 3, 3])] {
            let populations =
                BTreeMap::from([(Population::Function("fake_branch".into()), entries)]);
            let ledger = plan.own_work(&populations).unwrap().components();
            assert_eq!([ledger[0], ledger[1], ledger[5]], expected.map(Some));
            assert_eq!(ledger[7], None);
        }
        assert_callback_regions();
        assert_loop_regions();
        assert_propagation_ownership();
        assert_unsupported_sources();
    }

    fn assert_callback_regions() {
        let body: syn::Block = syn::parse_quote!({
            let f = |x| x == 1;
        });
        let comparison: syn::Expr = syn::parse_quote!(x == 1);
        let mut profiles = Profiles::default();
        profiles
            .tests
            .insert(tokens(&comparison), TestProfile::Scalar);
        let plan = inspect("fake_callback", body.stmts.iter().enumerate(), &profiles).unwrap();
        assert_eq!(plan.regions.len(), 2);
        let populations = plan
            .regions
            .iter()
            .map(|region| {
                let entries = match region.population {
                    Population::Function(_) => 1,
                    Population::Callback(_) => 7,
                    Population::LoopBody(_) | Population::LoopTest(_) => {
                        panic!("unexpected loop region")
                    }
                };
                (region.population.clone(), entries)
            })
            .collect();
        let ledger = plan.own_work(&populations).unwrap().components();
        assert_eq!(
            [ledger[0], ledger[1], ledger[5]],
            [Some(24), Some(0), Some(7)]
        );
        assert_eq!(
            plan.own_work(&BTreeMap::new()).err(),
            Some(Refusal::PopulationRoster)
        );
    }

    fn assert_loop_regions() {
        let body: syn::Block = syn::parse_quote!({
            for x in xs {
                let y = x;
            }
        });
        let plan = inspect(
            "fake_loop",
            body.stmts.iter().enumerate(),
            &Profiles::default(),
        )
        .unwrap();
        assert_eq!(plan.regions.len(), 3);
        let mut populations: BTreeMap<_, _> = plan
            .regions
            .iter()
            .map(|region| {
                let entries = match region.population {
                    Population::Function(_) => 1,
                    Population::LoopBody(_) => 4,
                    Population::LoopTest(_) => 5,
                    Population::Callback(_) => panic!("unexpected callback region"),
                };
                (region.population.clone(), entries)
            })
            .collect();
        let ledger = plan.own_work(&populations).unwrap().components();
        assert_eq!(
            [ledger[0], ledger[1], ledger[5]],
            [Some(15), Some(5), Some(0)]
        );
        let body_population = populations
            .keys()
            .find(|key| matches!(key, Population::LoopBody(_)))
            .unwrap()
            .clone();
        assert_eq!(populations.remove(&body_population), Some(4));
        for count in populations.values_mut() {
            *count = 0;
        }
        assert_eq!(
            plan.own_work(&populations).err(),
            Some(Refusal::PopulationRoster)
        );
        assert_eq!(plan.opaque_entries.len(), 1);
    }

    fn assert_propagation_ownership() {
        let body: syn::Block = syn::parse_quote!({
            result?;
        });
        let operand: syn::Expr = syn::parse_quote!(result?);
        let mut profiles = Profiles::default();
        profiles.tests.insert(
            tokens(&operand),
            TestProfile::Helper("fake#0:IdentityResidual".into()),
        );
        let plan = inspect("fake_try", body.stmts.iter().enumerate(), &profiles).unwrap();
        let populations = BTreeMap::from([(Population::Function("fake_try".into()), 1)]);
        let ledger = plan.own_work(&populations).unwrap().components();
        assert_eq!(
            [ledger[0], ledger[1], ledger[5]],
            [Some(3), Some(0), Some(0)]
        );
        assert_eq!(
            plan.events
                .iter()
                .filter(|event| event.covered_by.is_some())
                .count(),
            1
        );
        assert!(plan.events.iter().any(|event| event.covered_by.as_deref()
            == Some("fake#0:IdentityResidual")
            && event.units == [0, 1, 1]));
    }

    fn assert_unsupported_sources() {
        let unsupported: [syn::Block; 7] = [
            syn::parse_quote!({
                [1, 2];
            }),
            syn::parse_quote!({ loop {} }),
            syn::parse_quote!({ while false {} }),
            syn::parse_quote!({ async {} }),
            syn::parse_quote!({ unsafe {} }),
            syn::parse_quote!({
                x + y;
            }),
            syn::parse_quote!({
                (|| true)();
            }),
        ];
        for body in unsupported {
            assert!(matches!(
                inspect(
                    "fake_unsupported",
                    body.stmts.iter().enumerate(),
                    &Profiles::default()
                )
                .err(),
                Some(Refusal::Syntax(_))
            ));
        }
        let comparison: syn::Block = syn::parse_quote!({
            x == y;
        });
        assert!(matches!(
            inspect(
                "fake_untyped",
                comparison.stmts.iter().enumerate(),
                &Profiles::default()
            )
            .err(),
            Some(Refusal::TestProfile(_))
        ));
        let body: syn::Block = syn::parse_quote!({
            let x = 1;
        });
        let plan = inspect(
            "fake_overflow",
            body.stmts.iter().enumerate(),
            &Profiles::default(),
        )
        .unwrap();
        let populations =
            BTreeMap::from([(Population::Function("fake_overflow".into()), u64::MAX)]);
        assert_eq!(plan.own_work(&populations), Err(Refusal::Overflow));
    }
}
