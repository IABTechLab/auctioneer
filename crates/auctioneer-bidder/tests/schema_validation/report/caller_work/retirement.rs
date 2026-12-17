//! Source-owned retirement children only: rejected Imp, schema `ErrorEntry`
//! temporaries, and temporary reporting keys. No scoped/request-root retirement.
//! Normal transfer hands owners onward; `LastRelease` remains unresolved.
//! Numeric shells delegate to the existing observation owner, never copied H.

use crate::schema_validation::{
    operations::{
        WorkLedger,
        premises::{CurrentPremiseObservation, RetirementShell, Shell},
    },
    type_support::{Id, LastRelease, NominalRule, NormalRetirement, OwnedNormalRetirement, Rule},
    work::{
        CallerAdmissionSource, CallerImpPreservation, CallerInspection, CallerStorageSource,
        CapExpression, SourceLifeRule,
    },
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum Refusal {
    Source,
    Type,
    ImpPreservation,
    Operand(Box<Operand>),
    Domain,
    Numeric,
    Overflow,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum Root {
    RejectedImp,
    ErrorTemporary,
    KeyTemporary,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum Step {
    Field(String),
    Element,
    Pointee,
    Key,
    Value,
    Variant(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct Place {
    pub owner: Id,
    pub path: Vec<Step>,
}

impl Place {
    fn child(&self, step: Step) -> Self {
        let mut child = self.clone();
        child.path.push(step);
        child
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum Operand {
    RejectedImps,
    ErrorTemporaries,
    KeyTemporaries,
    Cap(CapExpression),
    Length(Place),
    Capacity(Place),
    MapNodes(Place),
    Allocated(Place),
    PointeeBytes { place: Place, source_type: Rule },
    JsonNodes(Place),
    JsonVectorLength(Place),
    JsonVectorCapacity(Place),
    JsonMapLength(Place),
    JsonMapNodes(Place),
    JsonStringCapacity(Place),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum Count {
    Literal(u64),
    Operand(Box<Operand>),
    Add(Vec<Self>),
    Multiply(Vec<Self>),
    Maximum(Vec<Self>),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum ShellExpr {
    Scalar,
    Struct(u64),
    Tag,
    StringUpper,
    BoxedUpper,
    VectorUpper { length: Count },
    String { capacity: Count },
    RawString { allocated: Count },
    Vector { length: Count, capacity: Count },
    Boxed { bytes: Count },
    Map { length: Count, nodes: Count },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum Expr {
    Shell {
        kind: ShellExpr,
        children: Vec<Self>,
    },
    Sum(Vec<Self>),
    Maximum(Vec<Self>),
    Repeat {
        count: Count,
        body: Box<Self>,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum DropProgram {
    Scalar,
    Number,
    String,
    RawString,
    JsonValue,
    Struct {
        owner: Id,
        fields: Vec<(String, Self)>,
    },
    ActiveTag(Vec<(String, Self)>),
    Children(Vec<(String, Self)>),
    Vector(Box<Self>),
    Boxed {
        source_type: Rule,
        child: Box<Self>,
    },
    Map {
        key: Box<Self>,
        value: Box<Self>,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct Application {
    pub root: Root,
    pub owner: Id,
    pub program: DropProgram,
    pub expression: Expr,
    // Parent whole Entry/Push/Retain owns the driver/protocol exactly once.
    pub source_rules: Vec<SourceLifeRule>,
}

pub(in crate::schema_validation) struct Source<'pair, 'model> {
    paired: &'pair NormalRetirement<'model>,
    caller: &'model CallerInspection,
    admission: CallerAdmissionSource,
    preservation: CallerImpPreservation,
    scopes: CapExpression,
    impressions: CapExpression,
    applications: [Application; 3],
    handoffs: Vec<SourceLifeRule>,
    last_release: LastRelease,
}

fn operand(value: Operand) -> Count {
    Count::Operand(Box::new(value))
}
fn shell(kind: ShellExpr, children: Vec<Expr>) -> Expr {
    Expr::Shell { kind, children }
}
fn repeated(count: Count, body: Expr) -> Expr {
    Expr::Repeat {
        count,
        body: Box::new(body),
    }
}

impl Count {
    fn value(&self, values: &impl Fn(&Operand) -> Option<u64>) -> Result<u64, Refusal> {
        match self {
            Self::Literal(value) => Ok(*value),
            Self::Operand(symbol) => values(symbol).ok_or_else(|| Refusal::Operand(symbol.clone())),
            Self::Add(children) => children.iter().try_fold(0_u64, |total, child| {
                total
                    .checked_add(child.value(values)?)
                    .ok_or(Refusal::Overflow)
            }),
            Self::Multiply(children) => {
                let terms = children
                    .iter()
                    .map(|child| child.value(values))
                    .collect::<Result<Vec<_>, _>>()?;
                terms.into_iter().try_fold(1_u64, |total, term| {
                    total.checked_mul(term).ok_or(Refusal::Overflow)
                })
            }
            Self::Maximum(children) => children
                .iter()
                .map(|child| child.value(values))
                .collect::<Result<Vec<_>, _>>()?
                .into_iter()
                .max()
                .ok_or(Refusal::Domain),
        }
    }
}

impl ShellExpr {
    fn resolve(
        &self,
        values: &impl Fn(&Operand) -> Option<u64>,
    ) -> Result<RetirementShell, Refusal> {
        Ok(match self {
            Self::Scalar => RetirementShell::Scalar,
            Self::Struct(fields) => RetirementShell::Struct { fields: *fields },
            Self::Tag => RetirementShell::Tag,
            Self::StringUpper => RetirementShell::String { allocated: true },
            Self::BoxedUpper => RetirementShell::Boxed { allocated: true },
            Self::VectorUpper { length } => RetirementShell::Vector {
                elements: length.value(values)?,
                allocated: true,
            },
            Self::String { capacity } => RetirementShell::String {
                allocated: capacity.value(values)? > 0,
            },
            Self::RawString { allocated } => {
                let flag = allocated.value(values)?;
                if flag > 1 {
                    return Err(Refusal::Domain);
                }
                RetirementShell::BoxedStr {
                    allocated: flag != 0,
                }
            }
            Self::Vector { length, capacity } => {
                let elements = length.value(values)?;
                let retained = capacity.value(values)?;
                if elements > retained {
                    return Err(Refusal::Domain);
                }
                RetirementShell::Vector {
                    elements,
                    allocated: retained > 0,
                }
            }
            Self::Boxed { bytes } => RetirementShell::Boxed {
                allocated: bytes.value(values)? > 0,
            },
            Self::Map { length, nodes } => {
                let entries = length.value(values)?;
                let retained = nodes.value(values)?;
                if entries > 0 && retained == 0 {
                    return Err(Refusal::Domain);
                }
                RetirementShell::Map {
                    entries,
                    nodes: retained,
                }
            }
        })
    }
}

fn zero(numeric: &CurrentPremiseObservation) -> Result<WorkLedger, Refusal> {
    numeric
        .caller()
        .shell(Shell::Primitive, 0, &[])
        .map_err(|_error| Refusal::Numeric)
}

fn add(left: WorkLedger, right: &WorkLedger) -> Result<WorkLedger, Refusal> {
    left.with_disjoint_helper_work(right)
        .ok_or(Refusal::Overflow)
}

// Logarithmic checked addition reuses the existing helper-unit composer.
// Validate body/operands even at zero; no unknown row disappears into 0*x.
fn scale(
    numeric: &CurrentPremiseObservation,
    body: WorkLedger,
    mut count: u64,
) -> Result<WorkLedger, Refusal> {
    let mut total = zero(numeric)?;
    let mut factor = body;
    while count > 0 {
        if count & 1 != 0 {
            total = add(total, &factor)?;
        }
        count >>= 1_u32;
        if count > 0 {
            factor = add(factor.clone(), &factor)?;
        }
    }
    Ok(total)
}

fn dominates(left: &WorkLedger, right: &WorkLedger) -> Result<bool, Refusal> {
    let mut greater = true;
    for (a, b) in left.components().into_iter().zip(right.components()) {
        match (a, b) {
            (Some(a_value), Some(b_value)) => greater &= a_value >= b_value,
            (None, None) => {}
            (Some(_), None) | (None, Some(_)) => return Err(Refusal::Domain),
        }
    }
    Ok(greater)
}

impl Expr {
    pub(in crate::schema_validation) fn evaluate(
        &self,
        numeric: &CurrentPremiseObservation,
        values: &impl Fn(&Operand) -> Option<u64>,
    ) -> Result<WorkLedger, Refusal> {
        match self {
            Self::Shell { kind, children } => {
                let shape = kind.resolve(values)?;
                let rows = children
                    .iter()
                    .map(|child| child.evaluate(numeric, values))
                    .collect::<Result<Vec<_>, _>>()?;
                numeric
                    .caller()
                    .retirement(shape, &rows)
                    .map_err(|_error| Refusal::Numeric)
            }
            Self::Sum(children) => {
                let rows = children
                    .iter()
                    .map(|child| child.evaluate(numeric, values))
                    .collect::<Result<Vec<_>, _>>()?;
                rows.iter().try_fold(zero(numeric)?, add)
            }
            Self::Maximum(children) => {
                let rows = children
                    .iter()
                    .map(|child| child.evaluate(numeric, values))
                    .collect::<Result<Vec<_>, _>>()?;
                let mut maximum = zero(numeric)?;
                for row in rows {
                    let replaces = dominates(&row, &maximum)?;
                    if !replaces && !dominates(&maximum, &row)? {
                        return Err(Refusal::Domain);
                    }
                    if replaces {
                        maximum = row;
                    }
                }
                // Every leaf is the same H row; a dominating row realizes the
                // componentwise maximum without inventing coefficients.
                Ok(maximum)
            }
            Self::Repeat { count, body } => {
                let row = body.evaluate(numeric, values)?;
                let population = count.value(values)?;
                scale(numeric, row, population)
            }
        }
    }
}

fn drop_program(
    rule: &Rule,
    nodes: &BTreeMap<Id, NominalRule>,
    active: &mut BTreeSet<Id>,
) -> Result<DropProgram, Refusal> {
    Ok(match rule {
        Rule::Scalar => DropProgram::Scalar,
        Rule::String => DropProgram::String,
        Rule::RawString => DropProgram::RawString,
        Rule::Value => DropProgram::JsonValue,
        Rule::Number => DropProgram::Number,
        Rule::Option(payload) => DropProgram::ActiveTag(vec![
            ("None".to_owned(), DropProgram::Children(Vec::new())),
            ("Some".to_owned(), drop_program(payload, nodes, active)?),
        ]),
        Rule::Vector(child) => DropProgram::Vector(Box::new(drop_program(child, nodes, active)?)),
        Rule::SizedBox(child) => DropProgram::Boxed {
            source_type: child.as_ref().clone(),
            child: Box::new(drop_program(child, nodes, active)?),
        },
        Rule::TreeMap { key, value } => DropProgram::Map {
            key: Box::new(drop_program(key, nodes, active)?),
            value: Box::new(drop_program(value, nodes, active)?),
        },
        Rule::Own(owner) => {
            if !active.insert(owner.clone()) {
                return Err(Refusal::Type);
            }
            let source = nodes.get(owner).ok_or(Refusal::Type)?;
            let program = nominal_program(owner, source, nodes, active)?;
            active.remove(owner);
            program
        }
    })
}

fn nominal_program(
    owner: &Id,
    rule: &NominalRule,
    nodes: &BTreeMap<Id, NominalRule>,
    active: &mut BTreeSet<Id>,
) -> Result<DropProgram, Refusal> {
    Ok(match rule {
        NominalRule::ScalarEnum => DropProgram::Scalar,
        NominalRule::Struct(fields) => DropProgram::Struct {
            owner: owner.clone(),
            fields: fields
                .iter()
                .map(|(name, child)| Ok((name.clone(), drop_program(child, nodes, active)?)))
                .collect::<Result<_, Refusal>>()?,
        },
        NominalRule::JsonField { payload } => DropProgram::ActiveTag(vec![
            ("Missing".to_owned(), DropProgram::Children(Vec::new())),
            ("Null".to_owned(), DropProgram::Children(Vec::new())),
            ("Value".to_owned(), drop_program(payload, nodes, active)?),
        ]),
        NominalRule::FixedPayloadEnum(variants) => DropProgram::ActiveTag(
            variants
                .iter()
                .map(|variant| {
                    let fields = variant
                        .fields()
                        .iter()
                        .map(|(name, _ty, child)| {
                            Ok((name.clone(), drop_program(child, nodes, active)?))
                        })
                        .collect::<Result<_, Refusal>>()?;
                    Ok((variant.name().to_owned(), DropProgram::Children(fields)))
                })
                .collect::<Result<_, Refusal>>()?,
        ),
    })
}

fn field_children(fields: &[(String, DropProgram)], place: &Place) -> Result<Vec<Expr>, Refusal> {
    fields
        .iter()
        .map(|(name, child)| drop_expression(child, &place.child(Step::Field(name.clone()))))
        .collect()
}

fn drop_expression(program: &DropProgram, place: &Place) -> Result<Expr, Refusal> {
    Ok(match program {
        // Existing scalar/Number dependency profile; no new Number layout.
        DropProgram::Scalar | DropProgram::Number => shell(ShellExpr::Scalar, Vec::new()),
        DropProgram::String => shell(
            ShellExpr::String {
                capacity: operand(Operand::Capacity(place.clone())),
            },
            Vec::new(),
        ),
        DropProgram::RawString => shell(
            ShellExpr::RawString {
                allocated: operand(Operand::Allocated(place.clone())),
            },
            Vec::new(),
        ),
        DropProgram::Struct { fields, .. } => shell(
            ShellExpr::Struct(u64::try_from(fields.len()).map_err(|_error| Refusal::Overflow)?),
            field_children(fields, place)?,
        ),
        DropProgram::Children(fields) => Expr::Sum(field_children(fields, place)?),
        DropProgram::ActiveTag(alternatives) => {
            let children = alternatives
                .iter()
                .map(|(name, child)| {
                    drop_expression(child, &place.child(Step::Variant(name.clone())))
                })
                .collect::<Result<Vec<_>, _>>()?;
            shell(ShellExpr::Tag, vec![Expr::Maximum(children)])
        }
        DropProgram::Vector(child) => {
            let length = operand(Operand::Length(place.clone()));
            shell(
                ShellExpr::Vector {
                    length: length.clone(),
                    capacity: operand(Operand::Capacity(place.clone())),
                },
                vec![repeated(
                    length,
                    drop_expression(child, &place.child(Step::Element))?,
                )],
            )
        }
        DropProgram::Boxed { source_type, child } => shell(
            ShellExpr::Boxed {
                bytes: operand(Operand::PointeeBytes {
                    place: place.clone(),
                    source_type: source_type.clone(),
                }),
            },
            vec![drop_expression(child, &place.child(Step::Pointee))?],
        ),
        DropProgram::Map { key, value } => {
            let length = operand(Operand::Length(place.clone()));
            shell(
                ShellExpr::Map {
                    length: length.clone(),
                    nodes: operand(Operand::MapNodes(place.clone())),
                },
                vec![repeated(
                    length,
                    Expr::Sum(vec![
                        drop_expression(key, &place.child(Step::Key))?,
                        drop_expression(value, &place.child(Step::Value))?,
                    ]),
                )],
            )
        }
        DropProgram::JsonValue => json_expression(place),
    })
}

// A conservative per-Value envelope for the existing whole JSON profile.
// Tags, scalar leaves, strings/keys and container shells keep distinct owners.
// Maxima are PRE-mutation source operands, including retained-empty capacity.
fn json_expression(place: &Place) -> Expr {
    let string = shell(
        ShellExpr::String {
            capacity: operand(Operand::JsonStringCapacity(place.clone())),
        },
        Vec::new(),
    );
    repeated(
        operand(Operand::JsonNodes(place.clone())),
        Expr::Sum(vec![
            shell(ShellExpr::Scalar, Vec::new()),
            shell(ShellExpr::Scalar, Vec::new()),
            string.clone(),
            string,
            shell(
                ShellExpr::Vector {
                    length: operand(Operand::JsonVectorLength(place.clone())),
                    capacity: operand(Operand::JsonVectorCapacity(place.clone())),
                },
                Vec::new(),
            ),
            shell(
                ShellExpr::Map {
                    length: operand(Operand::JsonMapLength(place.clone())),
                    nodes: operand(Operand::JsonMapNodes(place.clone())),
                },
                Vec::new(),
            ),
        ]),
    )
}

fn rules_for(root: Root, rules: &[SourceLifeRule]) -> Vec<SourceLifeRule> {
    rules
        .iter()
        .filter(|rule| {
            matches!(
                (root, rule),
                (Root::RejectedImp, SourceLifeRule::RetainDriver { .. })
                    | (Root::ErrorTemporary, SourceLifeRule::ErrorTransfer { .. })
                    | (
                        Root::KeyTemporary,
                        SourceLifeRule::VacantReportingEntry { .. }
                    )
            )
        })
        .cloned()
        .collect()
}

fn application(
    root: Root,
    owner: &Id,
    nodes: &BTreeMap<Id, NominalRule>,
    rules: &[SourceLifeRule],
) -> Result<Application, Refusal> {
    let source_rules = rules_for(root, rules);
    if source_rules.is_empty() {
        return Err(Refusal::Source);
    }
    let program = drop_program(&Rule::Own(owner.clone()), nodes, &mut BTreeSet::new())?;
    let place = Place {
        owner: owner.clone(),
        path: Vec::new(),
    };
    let count = match root {
        Root::RejectedImp => Operand::RejectedImps,
        Root::ErrorTemporary => Operand::ErrorTemporaries,
        Root::KeyTemporary => Operand::KeyTemporaries,
    };
    let expression = repeated(operand(count), drop_expression(&program, &place)?);
    Ok(Application {
        root,
        owner: owner.clone(),
        program,
        expression,
        source_rules,
    })
}

pub(in crate::schema_validation) fn derive<'pair, 'model>(
    paired: &'pair NormalRetirement<'model>,
    caller: &'model CallerInspection,
) -> Result<Source<'pair, 'model>, Refusal> {
    let joined = paired
        .bind_caller_storage(caller)
        .map_err(|_error| Refusal::Type)?;
    let fields = joined.fields();
    let source = joined.source();
    let admission = caller
        .admission_stack_source()
        .map_err(|_error| Refusal::Source)?;
    let preservation = caller
        .imp_preservation_source(&admission)
        .map_err(|_error| Refusal::ImpPreservation)?;
    preservation
        .matches_admission(&admission)
        .map_err(|_error| Refusal::ImpPreservation)?;
    let applications = [
        application(
            Root::RejectedImp,
            fields.impression().id(),
            paired.nodes(),
            source.rules(),
        )?,
        application(
            Root::ErrorTemporary,
            fields.report().id(),
            paired.nodes(),
            source.rules(),
        )?,
        application(
            Root::KeyTemporary,
            fields.key().id(),
            paired.nodes(),
            source.rules(),
        )?,
    ];
    let handoffs = source
        .rules()
        .iter()
        .filter(|rule| {
            matches!(
                rule,
                SourceLifeRule::RequestBorrow { .. }
                    | SourceLifeRule::ScopedRequestOwner { .. }
                    | SourceLifeRule::ReportingHandoff { .. }
            )
        })
        .cloned()
        .collect();
    let result = Source {
        paired,
        caller,
        admission,
        preservation,
        applications,
        handoffs,
        scopes: source.bidders().clone(),
        impressions: source.impressions().clone(),
        last_release: paired.last_release(),
    };
    result.check()?;
    Ok(result)
}

impl Source<'_, '_> {
    pub(in crate::schema_validation) fn check(&self) -> Result<(), Refusal> {
        let joined = self
            .paired
            .bind_caller_storage(self.caller)
            .map_err(|_error| Refusal::Type)?;
        let source = joined.source();
        let fields = joined.fields();
        if self
            .caller
            .admission_stack_source()
            .map_err(|_error| Refusal::Source)?
            != self.admission
            || self
                .caller
                .imp_preservation_source(&self.admission)
                .map_err(|_error| Refusal::ImpPreservation)?
                != self.preservation
            || self.preservation.impressions_upper() != source.impressions()
            || self.preservation.imp_nodes_upper() != source.scoped_nodes()
            || self.scopes != *source.bidders()
            || self.impressions != *source.impressions()
            || self.last_release != self.paired.last_release()
        {
            return Err(Refusal::Source);
        }
        let expected = [
            application(
                Root::RejectedImp,
                fields.impression().id(),
                self.paired.nodes(),
                source.rules(),
            )?,
            application(
                Root::ErrorTemporary,
                fields.report().id(),
                self.paired.nodes(),
                source.rules(),
            )?,
            application(
                Root::KeyTemporary,
                fields.key().id(),
                self.paired.nodes(),
                source.rules(),
            )?,
        ];
        if self.applications != expected {
            return Err(Refusal::Type);
        }
        let handoffs = source
            .rules()
            .iter()
            .filter(|rule| {
                matches!(
                    rule,
                    SourceLifeRule::RequestBorrow { .. }
                        | SourceLifeRule::ScopedRequestOwner { .. }
                        | SourceLifeRule::ReportingHandoff { .. }
                )
            })
            .cloned()
            .collect::<Vec<_>>();
        if self.handoffs != handoffs {
            return Err(Refusal::Source);
        }
        Ok(())
    }

    /// Project while the parent's actual checked source window is held.
    /// The caller retains this DATA only after its ordinary closing check.
    pub(in crate::schema_validation) fn owned(&self) -> Result<Owned, Refusal> {
        self.check()?;
        let source = self
            .caller
            .storage_source()
            .map_err(|_error| Refusal::Source)?
            .clone();
        let projection = Owned {
            paired: self
                .paired
                .owned_projection()
                .map_err(|_error| Refusal::Type)?,
            admission: self.admission.clone(),
            preservation: self.preservation.clone(),
            source,
            roots: self
                .applications
                .clone()
                .map(|application| (application.root, application.owner)),
            applications: self.applications.clone(),
            handoffs: self.handoffs.clone(),
            last_release: self.last_release,
        };
        projection.check()?;
        Ok(projection)
    }

    pub(in crate::schema_validation) fn common_upper(&self) -> Result<CommonUpper, Refusal> {
        self.owned()?.common_upper()
    }
}

/// No borrowed NormalRetirement/CallerInspection or self-reference survives.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct Owned {
    paired: OwnedNormalRetirement,
    admission: CallerAdmissionSource,
    preservation: CallerImpPreservation,
    source: CallerStorageSource,
    roots: [(Root, Id); 3],
    applications: [Application; 3],
    handoffs: Vec<SourceLifeRule>,
    last_release: LastRelease,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CommonUpper {
    source: Owned,
    applications: [Application; 3],
    // Content bytes only, not String capacity or allocator size.
    message_bytes_upper: u64,
}

fn cap(value: &CapExpression) -> Count {
    operand(Operand::Cap(value.clone()))
}
fn product(values: Vec<Count>) -> Count {
    Count::Multiply(values)
}
fn maximum(values: Vec<Count>) -> Count {
    Count::Maximum(values)
}

// The already-reviewed pinned BTree contract: every allocated node owns a
// distinct entry, except a possible empty leaf root. Assign one key to each
// nonempty node: b <= e + 1, including e=0,b=1. This changes no shell/rate.
// Basis: design 7.2.4 pinned map/node invariants and 7.2.5 default BTree drop.
fn map_nodes_upper(entries: Count) -> Count {
    Count::Add(vec![entries, Count::Literal(1)])
}

fn lift_count(count: &Count, owned: &Owned) -> Result<Count, Refusal> {
    let nodes = || cap(owned.preservation.imp_nodes_upper());
    Ok(match count {
        Count::Literal(value) => Count::Literal(*value),
        Count::Add(values) => Count::Add(
            values
                .iter()
                .map(|value| lift_count(value, owned))
                .collect::<Result<_, _>>()?,
        ),
        Count::Multiply(values) => Count::Multiply(
            values
                .iter()
                .map(|value| lift_count(value, owned))
                .collect::<Result<_, _>>()?,
        ),
        Count::Maximum(values) => Count::Maximum(
            values
                .iter()
                .map(|value| lift_count(value, owned))
                .collect::<Result<_, _>>()?,
        ),
        Count::Operand(symbol) => match symbol.as_ref() {
            Operand::Cap(value) => cap(value),
            Operand::KeyTemporaries => cap(owned.source.bidders()),
            Operand::RejectedImps => product(vec![
                cap(owned.source.bidders()),
                cap(owned.source.impressions()),
            ]),
            Operand::ErrorTemporaries => product(vec![
                cap(owned.source.bidders()),
                maximum(vec![Count::Literal(1), cap(owned.source.impressions())]),
            ]),
            Operand::Length(_)
            | Operand::JsonNodes(_)
            | Operand::JsonVectorLength(_)
            | Operand::JsonMapLength(_) => nodes(),
            Operand::MapNodes(_) | Operand::JsonMapNodes(_) => map_nodes_upper(nodes()),
            Operand::Capacity(_)
            | Operand::Allocated(_)
            | Operand::PointeeBytes { .. }
            | Operand::JsonVectorCapacity(_)
            | Operand::JsonStringCapacity(_) => {
                return Err(Refusal::Source);
            }
        },
    })
}

fn lift_shell(kind: &ShellExpr, owned: &Owned) -> Result<ShellExpr, Refusal> {
    Ok(match kind {
        ShellExpr::Scalar => ShellExpr::Scalar,
        ShellExpr::Struct(fields) => ShellExpr::Struct(*fields),
        ShellExpr::Tag => ShellExpr::Tag,
        // Allocation indicators have upper 1 independently of length/N,
        // including retained-empty String/Vec/Map owners and sized ZST Box.
        ShellExpr::String { .. } => ShellExpr::StringUpper,
        ShellExpr::RawString { .. } => ShellExpr::RawString {
            allocated: Count::Literal(1),
        },
        ShellExpr::Boxed { .. } => ShellExpr::BoxedUpper,
        ShellExpr::Vector { length, .. } | ShellExpr::VectorUpper { length } => {
            ShellExpr::VectorUpper {
                length: lift_count(length, owned)?,
            }
        }
        ShellExpr::Map { length, .. } => {
            let entries = lift_count(length, owned)?;
            ShellExpr::Map {
                length: entries.clone(),
                nodes: map_nodes_upper(entries),
            }
        }
        ShellExpr::StringUpper | ShellExpr::BoxedUpper => kind.clone(),
    })
}

fn lift_expression(expression: &Expr, owned: &Owned) -> Result<Expr, Refusal> {
    Ok(match expression {
        Expr::Shell { kind, children } => shell(
            lift_shell(kind, owned)?,
            children
                .iter()
                .map(|child| lift_expression(child, owned))
                .collect::<Result<_, _>>()?,
        ),
        Expr::Sum(children) => Expr::Sum(
            children
                .iter()
                .map(|child| lift_expression(child, owned))
                .collect::<Result<_, _>>()?,
        ),
        Expr::Maximum(children) => Expr::Maximum(
            children
                .iter()
                .map(|child| lift_expression(child, owned))
                .collect::<Result<_, _>>()?,
        ),
        Expr::Repeat { count, body } => {
            repeated(lift_count(count, owned)?, lift_expression(body, owned)?)
        }
    })
}

impl Owned {
    pub(in crate::schema_validation) fn check(&self) -> Result<(), Refusal> {
        let pair = self.paired.paired().map_err(|_error| Refusal::Type)?;
        self.preservation
            .matches_admission(&self.admission)
            .map_err(|_error| Refusal::ImpPreservation)?;
        if self.preservation.imp_nodes_upper() != self.source.scoped_nodes()
            || self.preservation.impressions_upper() != self.source.impressions()
            || self.last_release != pair.last_release()
        {
            return Err(Refusal::Source);
        }
        let mut rebuilt = Vec::new();
        for (root, owner) in &self.roots {
            rebuilt.push(application(
                *root,
                owner,
                pair.nodes(),
                self.source.rules(),
            )?);
        }
        if self.applications.as_slice() != rebuilt.as_slice()
            || self.roots.iter().map(|(root, _)| *root).collect::<Vec<_>>()
                != [Root::RejectedImp, Root::ErrorTemporary, Root::KeyTemporary]
        {
            return Err(Refusal::Type);
        }
        let handoffs = self
            .source
            .rules()
            .iter()
            .filter(|rule| {
                matches!(
                    rule,
                    SourceLifeRule::RequestBorrow { .. }
                        | SourceLifeRule::ScopedRequestOwner { .. }
                        | SourceLifeRule::ReportingHandoff { .. }
                )
            })
            .cloned()
            .collect::<Vec<_>>();
        if self.handoffs != handoffs {
            return Err(Refusal::Source);
        }
        check_fixed_reporting_programs(&self.applications)?;
        Ok(())
    }

    pub(in crate::schema_validation) fn common_upper(&self) -> Result<CommonUpper, Refusal> {
        self.check()?;
        let mut applications = Vec::new();
        for original in &self.applications {
            let mut lifted = original.clone();
            lifted.expression = lift_expression(&original.expression, self)?;
            applications.push(lifted);
        }
        let message_bytes_upper = self
            .source
            .fixed_messages()
            .iter()
            .map(|(_, bytes)| *bytes)
            .max()
            .ok_or(Refusal::Source)?;
        let result = CommonUpper {
            source: self.clone(),
            applications: applications.try_into().map_err(|_values| Refusal::Type)?,
            message_bytes_upper,
        };
        result.check()?;
        Ok(result)
    }

    pub(in crate::schema_validation) fn last_release(&self) -> LastRelease {
        self.last_release
    }
    pub(in crate::schema_validation) fn handoffs(&self) -> &[SourceLifeRule] {
        &self.handoffs
    }
}

fn check_fixed_reporting_programs(applications: &[Application; 3]) -> Result<(), Refusal> {
    let error = applications
        .iter()
        .find(|application| application.root == Root::ErrorTemporary)
        .ok_or(Refusal::Type)?;
    let key = applications
        .iter()
        .find(|application| application.root == Root::KeyTemporary)
        .ok_or(Refusal::Type)?;
    if !matches!(&error.program, DropProgram::Struct { fields, .. }
    if fields.as_slice() == [
        ("code".to_owned(), DropProgram::Scalar), ("message".to_owned(), DropProgram::String),
    ]) || !matches!(&key.program, DropProgram::Struct { fields, .. }
            if fields.as_slice() == [("0".to_owned(), DropProgram::RawString)])
    {
        return Err(Refusal::Type);
    }
    Ok(())
}

impl CommonUpper {
    pub(in crate::schema_validation) fn applications(&self) -> &[Application; 3] {
        &self.applications
    }
    pub(in crate::schema_validation) fn source(&self) -> &Owned {
        &self.source
    }
    pub(in crate::schema_validation) fn message_bytes_upper(&self) -> u64 {
        self.message_bytes_upper
    }

    pub(in crate::schema_validation) fn check(&self) -> Result<(), Refusal> {
        self.source.check()?;
        let messages = self
            .source
            .source
            .fixed_messages()
            .iter()
            .map(|(_, bytes)| *bytes)
            .max()
            .ok_or(Refusal::Source)?;
        if self.message_bytes_upper != messages {
            return Err(Refusal::Source);
        }
        for (original, lifted) in self.source.applications.iter().zip(&self.applications) {
            let mut expected = original.clone();
            expected.expression = lift_expression(&original.expression, &self.source)?;
            if *lifted != expected {
                return Err(Refusal::Source);
            }
            check_closed_expression(&lifted.expression, &self.source)?;
        }
        Ok(())
    }

    pub(in crate::schema_validation) fn evaluate(
        &self,
        numeric: &CurrentPremiseObservation,
        values: &impl Fn(&Operand) -> Option<u64>,
    ) -> Result<[WorkLedger; 3], Refusal> {
        self.check()?;
        zero(numeric)?;
        // All population operands were cap-lifted BEFORE this kernel call.
        self.applications
            .iter()
            .map(|application| application.expression.evaluate(numeric, values))
            .collect::<Result<Vec<_>, _>>()?
            .try_into()
            .map_err(|_rows| Refusal::Type)
    }
}

fn check_closed_count(count: &Count, owned: &Owned) -> Result<(), Refusal> {
    match count {
        Count::Literal(_) => Ok(()),
        Count::Operand(symbol) => {
            if let Operand::Cap(value) = symbol.as_ref()
                && [
                    owned.source.bidders(),
                    owned.source.impressions(),
                    owned.preservation.imp_nodes_upper(),
                ]
                .contains(&value)
            {
                Ok(())
            } else {
                Err(Refusal::Source)
            }
        }
        Count::Add(children) | Count::Multiply(children) | Count::Maximum(children) => {
            for child in children {
                check_closed_count(child, owned)?;
            }
            Ok(())
        }
    }
}

fn check_closed_expression(expression: &Expr, owned: &Owned) -> Result<(), Refusal> {
    match expression {
        Expr::Shell { kind, children } => {
            match kind {
                ShellExpr::Scalar
                | ShellExpr::Struct(_)
                | ShellExpr::Tag
                | ShellExpr::StringUpper
                | ShellExpr::BoxedUpper => {}
                ShellExpr::VectorUpper { length } => check_closed_count(length, owned)?,
                ShellExpr::RawString { allocated } => {
                    if *allocated != Count::Literal(1) {
                        return Err(Refusal::Source);
                    }
                }
                ShellExpr::Map { length, nodes } => {
                    check_closed_count(length, owned)?;
                    check_closed_count(nodes, owned)?;
                }
                ShellExpr::String { .. } | ShellExpr::Vector { .. } | ShellExpr::Boxed { .. } => {
                    return Err(Refusal::Source);
                }
            }
            for child in children {
                check_closed_expression(child, owned)?;
            }
        }
        Expr::Sum(children) | Expr::Maximum(children) => {
            for child in children {
                check_closed_expression(child, owned)?;
            }
        }
        Expr::Repeat { count, body } => {
            check_closed_count(count, owned)?;
            check_closed_expression(body, owned)?;
        }
    }
    Ok(())
}

#[cfg(test)]
pub(in crate::schema_validation) mod tests {
    use super::{
        BTreeMap, BTreeSet, CommonUpper, Count, CurrentPremiseObservation, DropProgram, Expr, Id,
        LastRelease, NominalRule, Operand, Place, Refusal, RetirementShell, Root, Rule, ShellExpr,
        Source, WorkLedger, drop_expression, drop_program, map_nodes_upper, operand, repeated,
        shell,
    };

    fn owner(name: &str) -> Id {
        Id {
            module: "fixture::types".to_owned(),
            name: name.to_owned(),
            arguments: Vec::new(),
        }
    }

    #[test]
    fn literal_default_drop_program_keeps_fields_and_refuses_missing_or_recursive_owners() {
        let id = owner("Payload");
        let nodes = BTreeMap::from([(
            id.clone(),
            NominalRule::Struct(vec![
                ("code".to_owned(), Rule::Scalar),
                ("message".to_owned(), Rule::String),
            ]),
        )]);
        assert_eq!(
            drop_program(&Rule::Own(id.clone()), &nodes, &mut BTreeSet::new()),
            Ok(DropProgram::Struct {
                owner: id.clone(),
                fields: vec![
                    ("code".to_owned(), DropProgram::Scalar),
                    ("message".to_owned(), DropProgram::String),
                ]
            })
        );
        assert_eq!(
            drop_program(
                &Rule::Own(id.clone()),
                &BTreeMap::new(),
                &mut BTreeSet::new()
            ),
            Err(Refusal::Type)
        );
        let cyclic = BTreeMap::from([(
            id.clone(),
            NominalRule::Struct(vec![("again".to_owned(), Rule::Own(id.clone()))]),
        )]);
        assert_eq!(
            drop_program(&Rule::Own(id), &cyclic, &mut BTreeSet::new()),
            Err(Refusal::Type)
        );
    }

    #[test]
    fn allocated_empty_shells_keep_capacity_and_node_operands() {
        let place = Place {
            owner: owner("Container"),
            path: Vec::new(),
        };
        let vector = ShellExpr::Vector {
            length: operand(Operand::Length(place.clone())),
            capacity: operand(Operand::Capacity(place.clone())),
        };
        let retained = |symbol: &Operand| match symbol {
            Operand::Length(_) => Some(0),
            Operand::Capacity(_) => Some(8),
            Operand::RejectedImps
            | Operand::ErrorTemporaries
            | Operand::KeyTemporaries
            | Operand::Cap(_)
            | Operand::MapNodes(_)
            | Operand::Allocated(_)
            | Operand::PointeeBytes { .. }
            | Operand::JsonNodes(_)
            | Operand::JsonVectorLength(_)
            | Operand::JsonVectorCapacity(_)
            | Operand::JsonMapLength(_)
            | Operand::JsonMapNodes(_)
            | Operand::JsonStringCapacity(_) => None,
        };
        assert_eq!(
            vector.resolve(&retained),
            Ok(RetirementShell::Vector {
                elements: 0,
                allocated: true
            })
        );
        assert_eq!(
            vector.resolve(&|symbol| match symbol {
                Operand::Length(_) => Some(0),
                Operand::RejectedImps
                | Operand::ErrorTemporaries
                | Operand::KeyTemporaries
                | Operand::Cap(_)
                | Operand::Capacity(_)
                | Operand::MapNodes(_)
                | Operand::Allocated(_)
                | Operand::PointeeBytes { .. }
                | Operand::JsonNodes(_)
                | Operand::JsonVectorLength(_)
                | Operand::JsonVectorCapacity(_)
                | Operand::JsonMapLength(_)
                | Operand::JsonMapNodes(_)
                | Operand::JsonStringCapacity(_) => None,
            }),
            Err(Refusal::Operand(Box::new(Operand::Capacity(place.clone()))))
        );
        assert_eq!(
            ShellExpr::Map {
                length: operand(Operand::Length(place.clone())),
                nodes: operand(Operand::MapNodes(place)),
            }
            .resolve(&|symbol| match symbol {
                Operand::Length(_) => Some(0),
                Operand::MapNodes(_) => Some(1),
                Operand::RejectedImps
                | Operand::ErrorTemporaries
                | Operand::KeyTemporaries
                | Operand::Cap(_)
                | Operand::Capacity(_)
                | Operand::Allocated(_)
                | Operand::PointeeBytes { .. }
                | Operand::JsonNodes(_)
                | Operand::JsonVectorLength(_)
                | Operand::JsonVectorCapacity(_)
                | Operand::JsonMapLength(_)
                | Operand::JsonMapNodes(_)
                | Operand::JsonStringCapacity(_) => None,
            }),
            Ok(RetirementShell::Map {
                entries: 0,
                nodes: 1
            })
        );
    }

    #[test]
    fn common_allocation_upper_preserves_empty_owners_without_abi_operands() {
        assert_eq!(
            ShellExpr::VectorUpper {
                length: Count::Literal(0)
            }
            .resolve(&|_| None),
            Ok(RetirementShell::Vector {
                elements: 0,
                allocated: true
            })
        );
        assert_eq!(
            ShellExpr::StringUpper.resolve(&|_| None),
            Ok(RetirementShell::String { allocated: true })
        );
        assert_eq!(
            ShellExpr::BoxedUpper.resolve(&|_| None),
            Ok(RetirementShell::Boxed { allocated: true })
        );
        assert_eq!(map_nodes_upper(Count::Literal(0)).value(&|_| None), Ok(1));
        assert_eq!(map_nodes_upper(Count::Literal(4)).value(&|_| None), Ok(5));
        assert_eq!(
            map_nodes_upper(Count::Literal(u64::MAX)).value(&|_| None),
            Err(Refusal::Overflow)
        );
    }

    // Parent calls this from its existing actual checked-window controls.
    pub(in crate::schema_validation) fn assert_common_source(
        source: &Source<'_, '_>,
        numeric: &CurrentPremiseObservation,
    ) {
        let common = source.common_upper().unwrap();
        assert_eq!(common.check(), Ok(()));
        assert_eq!(common.message_bytes_upper(), 42);
        assert_eq!(common.source().last_release(), LastRelease::Unresolved);
        assert_eq!(
            common
                .applications()
                .iter()
                .map(|application| application.root)
                .collect::<Vec<_>>(),
            [Root::RejectedImp, Root::ErrorTemporary, Root::KeyTemporary]
        );
        let values = |symbol: &Operand| {
            if let Operand::Cap(value) = symbol {
                if value == common.source.source.bidders() {
                    Some(2)
                } else if value == common.source.source.impressions() {
                    Some(3)
                } else if value == common.source.preservation.imp_nodes_upper() {
                    Some(4)
                } else {
                    None
                }
            } else {
                panic!("runtime container/layout operand escaped cap lifting: {symbol:?}")
            }
        };
        let [rejected, error, key] = common.evaluate(numeric, &values).unwrap();
        assert_rejected_imp_row(&rejected);
        assert_eq!(
            error.components(),
            [
                Some(2304),
                Some(1152),
                None,
                None,
                None,
                Some(1152),
                Some(0),
                Some(294_912),
                None,
                None,
                Some(36_864),
                None,
                Some(36_864),
                None,
            ]
        );
        assert_eq!(
            key.components(),
            [
                Some(512),
                Some(256),
                None,
                None,
                None,
                Some(256),
                Some(0),
                Some(0x0001_0000),
                None,
                None,
                Some(8192),
                None,
                Some(8192),
                None,
            ]
        );
        assert_empty_impression_rows(&common, numeric, &values);
        let mut drift = common.clone();
        assert!(matches!(
            drift.applications.first().unwrap().expression,
            Expr::Repeat { .. }
        ));
        drift.applications.first_mut().unwrap().expression = repeated(
            operand(Operand::Length(Place {
                owner: owner("Unfunded"),
                path: Vec::new(),
            })),
            shell(ShellExpr::Scalar, Vec::new()),
        );
        assert_eq!(drift.check(), Err(Refusal::Source));
        let mut changed_owned = common.source.clone();
        changed_owned.applications.first_mut().unwrap().owner = owner("Wrong");
        assert_eq!(changed_owned.check(), Err(Refusal::Type));
        assert!(matches!(
            common.evaluate(numeric, &|_| None),
            Err(Refusal::Operand(_))
        ));
    }

    fn assert_rejected_imp_row(rejected: &WorkLedger) {
        // Spec 7.2.5 K table, N=4, all totals in H:
        // Value=4*(1+1+2+2+7+25)=152; Map<String, Value>=25+4*(2+152)=641;
        // Format=4+1+1+641=647; Banner=7+(7+4*647)+3*2+3+641=3252;
        // Video=8+(1+7+4*2)+4*2+3+641=676; Native=5+3*3+641=655;
        // Audio=6+(1+7+4*2)+2*2+3+641=670; ExtImpPrebid=5+3*641+153=2081;
        // ImpExt=5+3+2082+153+641=2884;
        // Imp=11+2+3253+677+656+671+2+3+2+2885+641=8803.
        // Six rejected Imps cost 52818H; no drop-composer result is the oracle.
        assert_eq!(
            rejected.components(),
            [
                Some(3_380_352),
                Some(1_690_176),
                None,
                None,
                None,
                Some(1_690_176),
                Some(0),
                Some(432_685_056),
                None,
                None,
                Some(54_085_632),
                None,
                Some(54_085_632),
                None,
            ]
        );
    }

    fn assert_empty_impression_rows(
        common: &CommonUpper,
        numeric: &CurrentPremiseObservation,
        values: &impl Fn(&Operand) -> Option<u64>,
    ) {
        let zero_impressions = |symbol: &Operand| {
            if matches!(symbol, Operand::Cap(value)
                if value == common.source.source.impressions())
            {
                Some(0)
            } else {
                values(symbol)
            }
        };
        let [empty_rejected, empty_errors, _] =
            common.evaluate(numeric, &zero_impressions).unwrap();
        assert_eq!(
            empty_rejected.components(),
            [
                Some(0),
                Some(0),
                None,
                None,
                None,
                Some(0),
                Some(0),
                Some(0),
                None,
                None,
                Some(0),
                None,
                Some(0),
                None,
            ]
        );
        // ErrorEntry costs (3 struct + 1 code + 2 String)H. With two
        // bidders and no impressions, the per-bidder error floor costs 12H.
        assert_eq!(
            empty_errors.components(),
            [
                Some(768),
                Some(384),
                None,
                None,
                None,
                Some(384),
                Some(0),
                Some(98_304),
                None,
                None,
                Some(12_288),
                None,
                Some(12_288),
                None,
            ]
        );
    }

    // Called by the parent's existing actual-observation controls. No new
    // fixture reader or numeric table is introduced by this sidecar.
    pub(in crate::schema_validation) fn assert_current_rows(numeric: &CurrentPremiseObservation) {
        assert_vector_drop_row(numeric);
        assert_map_drop_row(numeric);
        assert_json_drop_row(numeric);
        let scalar = shell(ShellExpr::Scalar, Vec::new());
        assert_eq!(
            scalar.evaluate(numeric, &|_| None),
            numeric
                .caller()
                .retirement(RetirementShell::Scalar, &[])
                .map_err(|_error| Refusal::Numeric)
        );
        let place = Place {
            owner: owner("Vector"),
            path: Vec::new(),
        };
        let empty = shell(
            ShellExpr::Vector {
                length: Count::Literal(0),
                capacity: operand(Operand::Capacity(place.clone())),
            },
            Vec::new(),
        );
        assert_eq!(
            repeated(Count::Literal(0), empty.clone()).evaluate(numeric, &|_| None),
            Err(Refusal::Operand(Box::new(Operand::Capacity(place))))
        );
        assert_eq!(
            empty.evaluate(numeric, &|_| Some(8)),
            numeric
                .caller()
                .retirement(
                    RetirementShell::Vector {
                        elements: 0,
                        allocated: true
                    },
                    &[],
                )
                .map_err(|_error| Refusal::Numeric)
        );
        let expected = numeric
            .caller()
            .retirement(RetirementShell::Scalar, &[])
            .map_err(|_error| Refusal::Numeric)
            .unwrap();
        assert_eq!(
            repeated(Count::Literal(2), scalar).evaluate(numeric, &|_| None),
            expected
                .clone()
                .with_disjoint_helper_work(&expected)
                .ok_or(Refusal::Overflow)
        );
    }

    fn assert_vector_drop_row(numeric: &CurrentPremiseObservation) {
        let place = Place {
            owner: owner("Vector"),
            path: Vec::new(),
        };
        // Three String children: (2 + 3 + 1)H + 3*2H = 12H.
        let vector =
            drop_expression(&DropProgram::Vector(Box::new(DropProgram::String)), &place).unwrap();
        let values = [
            (Operand::Length(place.clone()), 3),
            (Operand::Capacity(place.clone()), 7),
            (Operand::Capacity(place.child(super::Step::Element)), 11),
        ];
        assert_eq!(
            vector
                .evaluate(numeric, &|symbol| {
                    values
                        .iter()
                        .find_map(|(expected, value)| (symbol == expected).then_some(*value))
                })
                .unwrap()
                .components(),
            [
                Some(768),
                Some(384),
                None,
                None,
                None,
                Some(384),
                Some(0),
                Some(98_304),
                None,
                None,
                Some(12_288),
                None,
                Some(12_288),
                None,
            ]
        );
    }

    fn assert_map_drop_row(numeric: &CurrentPremiseObservation) {
        let place = Place {
            owner: owner("Map"),
            path: Vec::new(),
        };
        // Five String/scalar pairs, two map nodes:
        // (2 + 2*5 + 3*2)H + 5*(2 + 1)H = 33H.
        let map = drop_expression(
            &DropProgram::Map {
                key: Box::new(DropProgram::String),
                value: Box::new(DropProgram::Scalar),
            },
            &place,
        )
        .unwrap();
        let values = [
            (Operand::Length(place.clone()), 5),
            (Operand::MapNodes(place.clone()), 2),
            (Operand::Capacity(place.child(super::Step::Key)), 11),
        ];
        assert_eq!(
            map.evaluate(numeric, &|symbol| {
                values
                    .iter()
                    .find_map(|(expected, value)| (symbol == expected).then_some(*value))
            })
            .unwrap()
            .components(),
            [
                Some(2112),
                Some(1056),
                None,
                None,
                None,
                Some(1056),
                Some(0),
                Some(270_336),
                None,
                None,
                Some(33_792),
                None,
                Some(33_792),
                None,
            ]
        );
    }

    fn assert_json_drop_row(numeric: &CurrentPremiseObservation) {
        let place = Place {
            owner: owner("Json"),
            path: Vec::new(),
        };
        // Three JSON nodes: 3*(1 + 1 + 2 + 2 + (2 + 2 + 1)
        // + (2 + 2*5 + 3*2))H = 87H, independent of the typed Imp tree.
        let json = drop_expression(&DropProgram::JsonValue, &place).unwrap();
        let values = [
            (Operand::JsonNodes(place.clone()), 3),
            (Operand::JsonStringCapacity(place.clone()), 11),
            (Operand::JsonVectorLength(place.clone()), 2),
            (Operand::JsonVectorCapacity(place.clone()), 7),
            (Operand::JsonMapLength(place.clone()), 5),
            (Operand::JsonMapNodes(place), 2),
        ];
        assert_eq!(
            json.evaluate(numeric, &|symbol| {
                values
                    .iter()
                    .find_map(|(expected, value)| (symbol == expected).then_some(*value))
            })
            .unwrap()
            .components(),
            [
                Some(5568),
                Some(2784),
                None,
                None,
                None,
                Some(2784),
                Some(0),
                Some(712_704),
                None,
                None,
                Some(89_088),
                None,
                Some(89_088),
                None,
            ]
        );
    }
}
