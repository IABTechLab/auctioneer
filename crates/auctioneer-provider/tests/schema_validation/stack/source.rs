//! Captured logical stack DATA only, not common completeness or target frames.
//! Helper/protocol/ordinary cleanup duties stay open, including partial failure
//! and unwind. Allocation-success does not erase those returning paths.

use super::FrameBytes;
use crate::schema_build::application::CapturedSeed;
use crate::schema_residency::descriptor::ValidationView;
use crate::schema_validation::operations::source_syntax::OriginalCall;
use crate::schema_validation::{
    handoff::{self, CheckedBodies},
    operations::{
        self, BodyOperations, Primitive, ServiceBinding,
        model::{self, Exit, Kind, Op, Recipe, Site},
    },
    storage::{OwnerSchedule, owner_schedule_data},
    work::SourceRole,
};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::iter::once;

pub(in crate::schema_validation) use format_bodies::{
    FormatDependencyProfile, FormatFrame, FormatFunction, FormatPath, FormatSlot, FormatSlotKind,
    FormatStackData, FormatStackRefusal, format_stack_data,
};

// The caller supplies the original, already source-bound call census. This
// checks coverage, not Rust name resolution, source identity or target bytes.
// Enum constructors are own syntax; their argument calls remain in the census.
pub(in crate::schema_validation) fn calls_have_stack_coverage(
    calls: &[OriginalCall],
    other_owners: &[(String, usize)],
    slots: &[(String, usize, &str)],
) -> bool {
    calls.iter().enumerate().all(|(index, call)| {
        if call.ordinal != index
            || calls
                .first()
                .is_some_and(|first| first.function != call.function)
        {
            return false;
        }
        let occurrence = calls
            .iter()
            .take(index)
            .filter(|prior| prior.expression == call.expression)
            .count();
        let named = other_owners
            .iter()
            .any(|(expression, ordinal)| *expression == call.expression && *ordinal == occurrence)
            || slots.iter().any(|(expression, ordinal, operation)| {
                *expression == call.expression && *ordinal == occurrence && !operation.is_empty()
            });
        let constructor = call.receiver.is_none()
            && call.arguments.len() == 1
            && matches!(call.callee.as_str(), "Ok" | "Err" | "Some");
        let returned_adapter = call.callee == "ok_or"
            && index
                .checked_add(1)
                .and_then(|next| calls.get(next))
                .is_some_and(|receiver| {
                    let receiver_occurrence = calls
                        .iter()
                        .take(receiver.ordinal)
                        .filter(|prior| prior.expression == receiver.expression)
                        .count();
                    call.receiver.as_ref() == Some(&receiver.expression)
                        && slots.iter().any(|(expression, ordinal, operation)| {
                            *expression == receiver.expression
                                && *ordinal == receiver_occurrence
                                && matches!(
                                    *operation,
                                    "u64::checked_add / Option::ok_or"
                                        | "u64::checked_sub / Option::ok_or"
                                        | "u32::checked_add / Option::ok_or"
                                )
                        })
                });
        let converted_receiver = call.callee == "u64 :: try_from"
            && calls.iter().enumerate().any(|(parent_index, parent)| {
                let parent_occurrence = calls
                    .iter()
                    .take(parent_index)
                    .filter(|prior| prior.expression == parent.expression)
                    .count();
                parent_index.checked_add(1) == Some(index)
                    && parent.callee == "ok"
                    && parent.receiver.as_ref() == Some(&call.expression)
                    && slots.iter().any(|(expression, ordinal, operation)| {
                        *expression == parent.expression
                            && *ordinal == parent_occurrence
                            && *operation == "u64::try_from / Result::ok"
                    })
            });
        named || constructor || returned_adapter || converted_receiver
    })
}

// Original format AST/census joins only. These paths add no work charges:
// engine P1/P2 stay globally owned, and target frames remain named unknowns.
mod format_bodies {
    use super::{OriginalCall, Primitive, operations};
    use crate::schema_validation::operations::source_syntax::{Ast, tokens};
    use quote::ToTokens;
    use std::collections::{BTreeMap, BTreeSet};
    use syn::{Expr, ExprCall, ExprClosure, ExprMethodCall, ExprRepeat, Stmt};

    #[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
    pub(in crate::schema_validation) enum FormatFunction {
        Uuid,
        Hostname,
    }

    impl FormatFunction {
        pub(in crate::schema_validation) fn source_function(self) -> &'static str {
            match self {
                Self::Uuid => "formats::uuid",
                Self::Hostname => "formats::hostname",
            }
        }
        pub(in crate::schema_validation) fn callee(self) -> &'static str {
            match self {
                Self::Uuid => "crate::schema::staging::formats::uuid",
                Self::Hostname => "crate::schema::staging::formats::hostname",
            }
        }
        pub(in crate::schema_validation) fn primitive(self) -> Primitive {
            match self {
                Self::Uuid => Primitive::UuidFormat,
                Self::Hostname => Primitive::HostnameFormat,
            }
        }
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub(in crate::schema_validation) enum FormatStackRefusal {
        Source(operations::FormatSourceBindingRefusal),
        Body,
        Census,
        Lifecycle,
    }

    // The whole dependency operation is selected by the bound original call,
    // not by an unqualified method spelling or an invented private body price.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub(in crate::schema_validation) enum FormatDependencyProfile {
        FixedH,
        UuidPrefix,
        UuidAsciiE,
        UuidViewHPlusT,
        UuidParserU1,
        ResultEPlusT,
        BorrowedScalarCleanup,
        CompletedReadH,
        OptionAccessorA1,
        OptionShellA1,
        InputHPlusT,
        EngineP1,
        EngineP2,
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub(in crate::schema_validation) enum FormatSlotKind {
        UuidBytes,
        UuidPrefix,
        UuidAscii,
        UuidAsBytes,
        UuidAsOut,
        UuidParser,
        UuidResult,
        BorrowedCleanup,
        HostnameLength,
        HostnameReadiness,
        HostnameBorrow,
        HostnameOption,
        HostnameResult,
        HostnameInput,
        EngineCacheCreate,
        EngineSearch,
        EngineCacheDrop,
    }

    impl FormatSlotKind {
        fn profile(self) -> FormatDependencyProfile {
            use FormatDependencyProfile as Profile;
            match self {
                Self::UuidBytes | Self::HostnameLength => Profile::FixedH,
                Self::UuidPrefix => Profile::UuidPrefix,
                Self::UuidAscii => Profile::UuidAsciiE,
                Self::UuidAsBytes | Self::UuidAsOut => Profile::UuidViewHPlusT,
                Self::UuidParser => Profile::UuidParserU1,
                Self::UuidResult => Profile::ResultEPlusT,
                Self::BorrowedCleanup => Profile::BorrowedScalarCleanup,
                Self::HostnameReadiness => Profile::CompletedReadH,
                Self::HostnameBorrow | Self::HostnameResult => Profile::OptionAccessorA1,
                Self::HostnameOption => Profile::OptionShellA1,
                Self::HostnameInput => Profile::InputHPlusT,
                Self::EngineCacheCreate | Self::EngineCacheDrop => Profile::EngineP2,
                Self::EngineSearch => Profile::EngineP1,
            }
        }
    }

    #[derive(Clone, Debug, Eq, PartialEq)]
    pub(in crate::schema_validation) struct FormatSlot {
        pub function: FormatFunction,
        pub kind: FormatSlotKind,
        pub profile: FormatDependencyProfile,
        pub expression: String,
        pub calls: Vec<OriginalCall>,
        pub target_bytes: Option<u64>,
        pub target_binding: Option<String>,
        pub exits: [&'static str; 3],
    }

    #[derive(Clone, Debug, Eq, PartialEq)]
    pub(in crate::schema_validation) enum FormatFrame {
        Function(FormatFunction),
        Callback {
            function: FormatFunction,
            expression: String,
            anchor: OriginalCall,
        },
        Operation(FormatSlot),
    }

    #[derive(Clone, Debug, Eq, PartialEq)]
    pub(in crate::schema_validation) struct FormatPath {
        pub function: FormatFunction,
        pub phase: &'static str,
        pub active: Vec<FormatFrame>,
        pub decoded_buffer_live: bool,
        pub hostname_cache_live: bool,
    }

    #[derive(Clone, Debug, Eq, PartialEq)]
    pub(in crate::schema_validation) struct FormatBuffer {
        pub name: &'static str,
        pub element: &'static str,
        pub elements: u64,
        pub initializer: String,
        pub parser: OriginalCall,
        pub escapes: bool,
    }

    #[derive(Clone, Debug, Eq, PartialEq)]
    pub(in crate::schema_validation) struct FormatBodyBinding {
        pub function: FormatFunction,
        pub original_function: Ast<syn::ItemFn>,
        pub calls: Vec<OriginalCall>,
    }

    #[derive(Clone, Debug, Eq, PartialEq)]
    pub(in crate::schema_validation) struct FormatStackData {
        pub bindings: Vec<FormatBodyBinding>,
        pub imports: Vec<Ast<syn::ItemUse>>,
        pub root_imports: Vec<Ast<syn::ItemUse>>,
        pub initializers: [Ast<syn::ItemFn>; 2],
        pub hostname_pattern: Ast<syn::ItemStatic>,
        pub hostname_source: Ast<syn::ItemConst>,
        pub paths: Vec<FormatPath>,
        // These are evaluated-before edges, not preorder census ordinals.
        pub before: Vec<(OriginalCall, OriginalCall)>,
        // This source-local object is distinct from every unknown frame slot.
        pub decoded: FormatBuffer,
        pub cache_constructor: OriginalCall,
        pub cache_search: OriginalCall,
        pub cache_release_scope: operations::HostnameCacheReleaseScope,
        // The report must join successful publication/completion to the exact
        // original initializer and cell before using CompletedReadH.
        pub completed_hostname_cell_required: bool,
        pub target_frames_unavailable: bool,
    }

    enum Call<'a> {
        Method(&'a ExprMethodCall),
        Function(&'a ExprCall),
    }

    struct Sites<'a> {
        function: FormatFunction,
        rows: &'a [OriginalCall],
        remaining: BTreeSet<usize>,
    }

    impl<'a> Sites<'a> {
        fn new(
            function: FormatFunction,
            census: &'a BTreeMap<String, Vec<OriginalCall>>,
        ) -> Result<Self, FormatStackRefusal> {
            let rows = census
                .get(function.source_function())
                .ok_or(FormatStackRefusal::Census)?;
            if rows.iter().enumerate().any(|(ordinal, row)| {
                row.function != function.source_function() || row.ordinal != ordinal
            }) {
                return Err(FormatStackRefusal::Census);
            }
            Ok(Self {
                function,
                rows,
                remaining: (0..rows.len()).collect(),
            })
        }
        fn call(&mut self, syntax: &Call<'_>) -> Result<OriginalCall, FormatStackRefusal> {
            let (expression, callee, receiver, arguments) = match syntax {
                Call::Method(call) => (
                    tokens(call),
                    call.method.to_string(),
                    Some(tokens(call.receiver.as_ref())),
                    call.args.iter().map(tokens).collect::<Vec<_>>(),
                ),
                Call::Function(call) => (
                    tokens(call),
                    tokens(call.func.as_ref()),
                    None,
                    call.args.iter().map(tokens).collect::<Vec<_>>(),
                ),
            };
            let mut found = self.rows.iter().filter(|row| row.expression == expression);
            let row = found.next().ok_or(FormatStackRefusal::Census)?;
            if found.next().is_some()
                || row.function != self.function.source_function()
                || row.callee != callee
                || row.receiver != receiver
                || row.arguments != arguments
                || !self.remaining.remove(&row.ordinal)
            {
                return Err(FormatStackRefusal::Census);
            }
            Ok(row.clone())
        }
        fn finish(self, original: &syn::ItemFn) -> Result<FormatBodyBinding, FormatStackRefusal> {
            if !self.remaining.is_empty() {
                return Err(FormatStackRefusal::Census);
            }
            Ok(FormatBodyBinding {
                function: self.function,
                original_function: original.clone().into(),
                calls: self.rows.to_vec(),
            })
        }
    }

    fn method(expression: &Expr) -> Result<&ExprMethodCall, FormatStackRefusal> {
        if let Expr::MethodCall(call) = expression {
            Ok(call)
        } else {
            Err(FormatStackRefusal::Body)
        }
    }

    fn function_call(expression: &Expr) -> Result<&ExprCall, FormatStackRefusal> {
        if let Expr::Call(call) = expression {
            Ok(call)
        } else {
            Err(FormatStackRefusal::Body)
        }
    }

    fn slot(
        function: FormatFunction,
        kind: FormatSlotKind,
        expression: String,
        calls: Vec<OriginalCall>,
    ) -> FormatFrame {
        FormatFrame::Operation(FormatSlot {
            function,
            kind,
            profile: kind.profile(),
            expression,
            calls,
            target_bytes: None,
            target_binding: None,
            exits: ["normal", "returned_error", "unwind"],
        })
    }

    #[derive(Clone)]
    struct Prefix {
        function: FormatFunction,
        active: Vec<FormatFrame>,
        decoded: bool,
        cache: bool,
    }

    impl Prefix {
        fn root(function: FormatFunction) -> Self {
            Self {
                function,
                active: vec![FormatFrame::Function(function)],
                decoded: false,
                cache: false,
            }
        }
        fn enter(&self, frame: FormatFrame) -> Self {
            let mut result = self.clone();
            result.active.push(frame);
            result
        }
        fn path(&self, phase: &'static str) -> FormatPath {
            FormatPath {
                function: self.function,
                phase,
                active: self.active.clone(),
                decoded_buffer_live: self.decoded,
                hostname_cache_live: self.cache,
            }
        }
        fn with(&self, phase: &'static str, frame: FormatFrame) -> FormatPath {
            self.enter(frame).path(phase)
        }
        fn call(
            &self,
            phase: &'static str,
            kind: FormatSlotKind,
            call: &OriginalCall,
        ) -> FormatPath {
            self.with(
                phase,
                slot(
                    self.function,
                    kind,
                    call.expression.clone(),
                    vec![call.clone()],
                ),
            )
        }
        fn cleanup(&self, phase: &'static str, syntax: impl ToTokens) -> FormatPath {
            self.with(
                phase,
                slot(
                    self.function,
                    FormatSlotKind::BorrowedCleanup,
                    tokens(&syntax),
                    Vec::new(),
                ),
            )
        }
    }

    struct UuidSyntax<'a> {
        any: &'a ExprMethodCall,
        bytes: &'a ExprMethodCall,
        callback: &'a ExprClosure,
        ascii: &'a ExprMethodCall,
        result: &'a ExprMethodCall,
        parser: &'a ExprCall,
        as_bytes: &'a ExprMethodCall,
        as_out: &'a ExprMethodCall,
        buffer: &'a ExprRepeat,
        elements: u64,
    }

    fn uuid_syntax(function: &syn::ItemFn) -> Result<UuidSyntax<'_>, FormatStackRefusal> {
        let [
            Stmt::Expr(Expr::If(prefix), None),
            Stmt::Local(decoded),
            Stmt::Expr(result_expression, None),
        ] = function.block.stmts.as_slice()
        else {
            return Err(FormatStackRefusal::Body);
        };
        let any = method(prefix.cond.as_ref())?;
        let bytes = method(any.receiver.as_ref())?;
        let mut arguments = any.args.iter();
        let Some(Expr::Closure(callback)) = arguments.next() else {
            return Err(FormatStackRefusal::Body);
        };
        if arguments.next().is_some() {
            return Err(FormatStackRefusal::Body);
        }
        let ascii = method(callback.body.as_ref())?;
        let result = method(result_expression)?;
        let parser = function_call(result.receiver.as_ref())?;
        if parser.args.len() != 2 {
            return Err(FormatStackRefusal::Body);
        }
        let as_bytes = method(parser.args.first().ok_or(FormatStackRefusal::Body)?)?;
        let as_out = method(parser.args.iter().nth(1).ok_or(FormatStackRefusal::Body)?)?;
        let initialized = decoded.init.as_ref().ok_or(FormatStackRefusal::Body)?;
        let Expr::Repeat(buffer) = initialized.expr.as_ref() else {
            return Err(FormatStackRefusal::Body);
        };
        let Expr::Lit(length_literal) = buffer.len.as_ref() else {
            return Err(FormatStackRefusal::Body);
        };
        let syn::Lit::Int(length) = &length_literal.lit else {
            return Err(FormatStackRefusal::Body);
        };
        let elements = length
            .base10_parse::<u64>()
            .map_err(|_error| FormatStackRefusal::Body)?;
        if elements != 16 {
            return Err(FormatStackRefusal::Body);
        }
        Ok(UuidSyntax {
            any,
            bytes,
            callback,
            ascii,
            result,
            parser,
            as_bytes,
            as_out,
            buffer,
            elements,
        })
    }

    struct UuidCalls {
        any: OriginalCall,
        bytes: OriginalCall,
        ascii: OriginalCall,
        result: OriginalCall,
        parser: OriginalCall,
        as_bytes: OriginalCall,
        as_out: OriginalCall,
        binding: FormatBodyBinding,
    }

    fn uuid_calls(
        function: &syn::ItemFn,
        syntax: &UuidSyntax<'_>,
        census: &BTreeMap<String, Vec<OriginalCall>>,
    ) -> Result<UuidCalls, FormatStackRefusal> {
        let mut sites = Sites::new(FormatFunction::Uuid, census)?;
        Ok(UuidCalls {
            any: sites.call(&Call::Method(syntax.any))?,
            bytes: sites.call(&Call::Method(syntax.bytes))?,
            ascii: sites.call(&Call::Method(syntax.ascii))?,
            result: sites.call(&Call::Method(syntax.result))?,
            parser: sites.call(&Call::Function(syntax.parser))?,
            as_bytes: sites.call(&Call::Method(syntax.as_bytes))?,
            as_out: sites.call(&Call::Method(syntax.as_out))?,
            binding: sites.finish(function)?,
        })
    }

    fn uuid_prefix_paths(
        function: &syn::ItemFn,
        syntax: &UuidSyntax<'_>,
        calls: &UuidCalls,
    ) -> Vec<FormatPath> {
        let root = Prefix::root(FormatFunction::Uuid);
        let driver = root.enter(slot(
            FormatFunction::Uuid,
            FormatSlotKind::UuidPrefix,
            calls.any.expression.clone(),
            vec![calls.any.clone()],
        ));
        let callback = driver.enter(FormatFrame::Callback {
            function: FormatFunction::Uuid,
            expression: tokens(syntax.callback),
            anchor: calls.any.clone(),
        });
        vec![
            root.call("bytes setup", FormatSlotKind::UuidBytes, &calls.bytes),
            callback.call(
                "uppercase callback",
                FormatSlotKind::UuidAscii,
                &calls.ascii,
            ),
            callback.cleanup("uppercase callback cleanup", syntax.callback),
            driver.cleanup("prefix cleanup", function.block.as_ref()),
            root.path("uppercase refusal"),
        ]
    }

    fn uuid_parser_paths(function: &syn::ItemFn, calls: &UuidCalls) -> Vec<FormatPath> {
        let mut root = Prefix::root(FormatFunction::Uuid);
        root.decoded = true;
        vec![
            root.path("decoded initialization"),
            root.call(
                "parser bytes argument",
                FormatSlotKind::UuidAsBytes,
                &calls.as_bytes,
            ),
            root.call(
                "parser output argument",
                FormatSlotKind::UuidAsOut,
                &calls.as_out,
            ),
            root.call("UUID parser", FormatSlotKind::UuidParser, &calls.parser),
            root.call("UUID result", FormatSlotKind::UuidResult, &calls.result),
            root.cleanup("UUID local cleanup", function.block.as_ref()),
        ]
    }

    struct UuidPaths {
        binding: FormatBodyBinding,
        paths: Vec<FormatPath>,
        before: Vec<(OriginalCall, OriginalCall)>,
        decoded: FormatBuffer,
    }

    fn uuid_paths(
        function: &syn::ItemFn,
        census: &BTreeMap<String, Vec<OriginalCall>>,
    ) -> Result<UuidPaths, FormatStackRefusal> {
        let syntax = uuid_syntax(function)?;
        let calls = uuid_calls(function, &syntax, census)?;
        let paths = uuid_prefix_paths(function, &syntax, &calls)
            .into_iter()
            .chain(uuid_parser_paths(function, &calls))
            .collect();
        let before = vec![
            (calls.bytes, calls.any),
            (calls.as_bytes, calls.as_out.clone()),
            (calls.as_out, calls.parser.clone()),
            (calls.parser.clone(), calls.result),
        ];
        Ok(UuidPaths {
            binding: calls.binding,
            paths,
            before,
            decoded: FormatBuffer {
                name: "decoded",
                element: "u8",
                elements: syntax.elements,
                initializer: tokens(syntax.buffer),
                parser: calls.parser,
                escapes: false,
            },
        })
    }

    struct HostnameSyntax<'a> {
        length: &'a ExprMethodCall,
        option: &'a ExprMethodCall,
        readiness: &'a ExprMethodCall,
        callback: &'a ExprClosure,
        constructor: &'a ExprMethodCall,
        result: &'a ExprMethodCall,
        search: &'a ExprMethodCall,
        earliest: &'a ExprMethodCall,
        setup: &'a ExprCall,
    }

    fn hostname_syntax(function: &syn::ItemFn) -> Result<HostnameSyntax<'_>, FormatStackRefusal> {
        let [Stmt::Expr(Expr::Binary(guard), None)] = function.block.stmts.as_slice() else {
            return Err(FormatStackRefusal::Body);
        };
        let Expr::Binary(length_guard) = guard.left.as_ref() else {
            return Err(FormatStackRefusal::Body);
        };
        let length = method(length_guard.left.as_ref())?;
        let option = method(guard.right.as_ref())?;
        let readiness = method(option.receiver.as_ref())?;
        let mut arguments = option.args.iter();
        let Some(Expr::Closure(callback)) = arguments.next() else {
            return Err(FormatStackRefusal::Body);
        };
        if arguments.next().is_some() {
            return Err(FormatStackRefusal::Body);
        }
        let Expr::Block(body) = callback.body.as_ref() else {
            return Err(FormatStackRefusal::Body);
        };
        let [Stmt::Local(cache), Stmt::Expr(result_expression, None)] = body.block.stmts.as_slice()
        else {
            return Err(FormatStackRefusal::Body);
        };
        let constructor = method(
            cache
                .init
                .as_ref()
                .ok_or(FormatStackRefusal::Body)?
                .expr
                .as_ref(),
        )?;
        let result = method(result_expression)?;
        let search = method(result.receiver.as_ref())?;
        if search.args.len() != 2 {
            return Err(FormatStackRefusal::Body);
        }
        let Some(Expr::Reference(input)) = search.args.iter().nth(1) else {
            return Err(FormatStackRefusal::Body);
        };
        let earliest = method(input.expr.as_ref())?;
        let setup = function_call(earliest.receiver.as_ref())?;
        Ok(HostnameSyntax {
            length,
            option,
            readiness,
            callback,
            constructor,
            result,
            search,
            earliest,
            setup,
        })
    }

    struct HostnameCalls {
        length: OriginalCall,
        option: OriginalCall,
        readiness: OriginalCall,
        constructor: OriginalCall,
        result: OriginalCall,
        search: OriginalCall,
        earliest: OriginalCall,
        setup: OriginalCall,
        binding: FormatBodyBinding,
    }

    fn hostname_calls(
        function: &syn::ItemFn,
        syntax: &HostnameSyntax<'_>,
        lifecycle: &operations::HostnameCacheLifecycle,
        census: &BTreeMap<String, Vec<OriginalCall>>,
    ) -> Result<HostnameCalls, FormatStackRefusal> {
        let mut sites = Sites::new(FormatFunction::Hostname, census)?;
        let result = HostnameCalls {
            length: sites.call(&Call::Method(syntax.length))?,
            option: sites.call(&Call::Method(syntax.option))?,
            readiness: sites.call(&Call::Method(syntax.readiness))?,
            constructor: sites.call(&Call::Method(syntax.constructor))?,
            result: sites.call(&Call::Method(syntax.result))?,
            search: sites.call(&Call::Method(syntax.search))?,
            earliest: sites.call(&Call::Method(syntax.earliest))?,
            setup: sites.call(&Call::Function(syntax.setup))?,
            binding: sites.finish(function)?,
        };
        if result.constructor != *lifecycle.constructor_call()
            || result.search != *lifecycle.search_call()
            || lifecycle.release_scope()
                != operations::HostnameCacheReleaseScope::IsSomeAndThenClosureExit
        {
            return Err(FormatStackRefusal::Lifecycle);
        }
        Ok(result)
    }

    fn hostname_prefix_paths(calls: &HostnameCalls) -> Vec<FormatPath> {
        let root = Prefix::root(FormatFunction::Hostname);
        vec![
            root.call(
                "length guard",
                FormatSlotKind::HostnameLength,
                &calls.length,
            ),
            root.path("length refusal"),
            root.call(
                "completed readiness",
                FormatSlotKind::HostnameReadiness,
                &calls.readiness,
            ),
            root.call(
                "pattern option borrow",
                FormatSlotKind::HostnameBorrow,
                &calls.readiness,
            ),
            root.call(
                "absent pattern refusal",
                FormatSlotKind::HostnameOption,
                &calls.option,
            ),
        ]
    }

    fn hostname_callback_prefix(syntax: &HostnameSyntax<'_>, calls: &HostnameCalls) -> Prefix {
        Prefix::root(FormatFunction::Hostname)
            .enter(slot(
                FormatFunction::Hostname,
                FormatSlotKind::HostnameOption,
                calls.option.expression.clone(),
                vec![calls.option.clone()],
            ))
            .enter(FormatFrame::Callback {
                function: FormatFunction::Hostname,
                expression: tokens(syntax.callback),
                anchor: calls.option.clone(),
            })
    }

    fn hostname_callback_paths(
        syntax: &HostnameSyntax<'_>,
        calls: &HostnameCalls,
    ) -> Vec<FormatPath> {
        let callback = hostname_callback_prefix(syntax, calls);
        let construction = callback.call(
            "cache construction",
            FormatSlotKind::EngineCacheCreate,
            &calls.constructor,
        );
        let mut cached = callback;
        cached.cache = true;
        let input = slot(
            FormatFunction::Hostname,
            FormatSlotKind::HostnameInput,
            calls.earliest.expression.clone(),
            vec![calls.setup.clone(), calls.earliest.clone()],
        );
        let mut retired = cached.clone();
        retired.cache = false;
        vec![
            construction,
            cached.with("input argument", input),
            cached.call(
                "hostname search",
                FormatSlotKind::EngineSearch,
                &calls.search,
            ),
            cached.call(
                "hostname result",
                FormatSlotKind::HostnameResult,
                &calls.result,
            ),
            cached.with(
                "cache default cleanup",
                slot(
                    FormatFunction::Hostname,
                    FormatSlotKind::EngineCacheDrop,
                    tokens(syntax.callback.body.as_ref()),
                    Vec::new(),
                ),
            ),
            retired.cleanup("borrowed callback local cleanup", syntax.callback),
            hostname_environment_cleanup(syntax, calls),
        ]
    }

    fn hostname_environment_cleanup(
        syntax: &HostnameSyntax<'_>,
        calls: &HostnameCalls,
    ) -> FormatPath {
        let driver = Prefix::root(FormatFunction::Hostname).enter(slot(
            FormatFunction::Hostname,
            FormatSlotKind::HostnameOption,
            calls.option.expression.clone(),
            vec![calls.option.clone()],
        ));
        driver.cleanup("borrowed callback environment cleanup", syntax.callback)
    }

    struct HostnamePaths {
        binding: FormatBodyBinding,
        paths: Vec<FormatPath>,
        before: Vec<(OriginalCall, OriginalCall)>,
    }

    fn hostname_paths(
        function: &syn::ItemFn,
        lifecycle: &operations::HostnameCacheLifecycle,
        census: &BTreeMap<String, Vec<OriginalCall>>,
    ) -> Result<HostnamePaths, FormatStackRefusal> {
        let syntax = hostname_syntax(function)?;
        let calls = hostname_calls(function, &syntax, lifecycle, census)?;
        let paths = hostname_prefix_paths(&calls)
            .into_iter()
            .chain(hostname_callback_paths(&syntax, &calls))
            .collect();
        Ok(HostnamePaths {
            binding: calls.binding,
            paths,
            before: vec![
                (calls.length, calls.readiness.clone()),
                (calls.readiness, calls.option),
                (calls.constructor, calls.setup.clone()),
                (calls.setup, calls.earliest.clone()),
                (calls.earliest, calls.search.clone()),
                (calls.search, calls.result),
            ],
        })
    }

    pub(in crate::schema_validation) fn format_stack_data(
        uuid: &operations::PrimitiveSource,
        hostname: &operations::HostnameCacheLifecycle,
        census: &BTreeMap<String, Vec<OriginalCall>>,
    ) -> Result<FormatStackData, FormatStackRefusal> {
        let source = operations::current_format_source_functions(uuid, hostname)
            .map_err(FormatStackRefusal::Source)?;
        let uuid_data = uuid_paths(source.uuid(), census)?;
        let hostname_paths = hostname_paths(source.hostname(), hostname, census)?;
        Ok(FormatStackData {
            bindings: vec![uuid_data.binding, hostname_paths.binding],
            imports: source.imports().to_vec(),
            root_imports: source.root_imports().to_vec(),
            initializers: source.initializers().clone(),
            hostname_pattern: source.hostname_pattern().clone().into(),
            hostname_source: source.hostname_source().clone().into(),
            paths: uuid_data
                .paths
                .into_iter()
                .chain(hostname_paths.paths)
                .collect(),
            before: uuid_data
                .before
                .into_iter()
                .chain(hostname_paths.before)
                .collect(),
            decoded: uuid_data.decoded,
            cache_constructor: hostname.constructor_call().clone(),
            cache_search: hostname.search_call().clone(),
            cache_release_scope: hostname.release_scope(),
            completed_hostname_cell_required: true,
            target_frames_unavailable: true,
        })
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::schema_validation::operations::source_syntax;
        use crate::schema_validation::work::format_source_fixture;

        fn fixture() -> (
            operations::PrimitiveSource,
            operations::HostnameCacheLifecycle,
            BTreeMap<String, Vec<OriginalCall>>,
        ) {
            let source = format_source_fixture();
            let inspected = operations::inspect_current_formats(source).unwrap();
            (
                inspected.uuid.unwrap(),
                operations::current_hostname_cache_lifecycle(source).unwrap(),
                inspected.functions,
            )
        }

        fn shape(path: &FormatPath) -> Vec<&'static str> {
            path.active
                .iter()
                .map(|frame| match frame {
                    FormatFrame::Function(_) => "function",
                    FormatFrame::Callback { .. } => "callback",
                    FormatFrame::Operation(_) => "operation",
                })
                .collect()
        }

        #[test]
        fn format_paths_pin_callback_overlap_argument_order_and_default_cleanup() {
            let (uuid, hostname, census) = fixture();
            let data = format_stack_data(&uuid, &hostname, &census).unwrap();
            assert_eq!(
                data.bindings
                    .iter()
                    .map(|row| (row.function, row.calls.len()))
                    .collect::<Vec<_>>(),
                [(FormatFunction::Uuid, 7), (FormatFunction::Hostname, 8)]
            );
            assert_format_path_roster(&data);
            assert_format_callback_and_argument_paths(&data);
            assert_format_cleanup_and_target_slots(&data, &hostname);
            assert_format_evaluation_order(&data);
            assert_format_dependency_profiles(&data);
        }

        fn assert_format_path_roster(data: &FormatStackData) {
            assert_eq!(
                data.paths.iter().map(|path| path.phase).collect::<Vec<_>>(),
                [
                    "bytes setup",
                    "uppercase callback",
                    "uppercase callback cleanup",
                    "prefix cleanup",
                    "uppercase refusal",
                    "decoded initialization",
                    "parser bytes argument",
                    "parser output argument",
                    "UUID parser",
                    "UUID result",
                    "UUID local cleanup",
                    "length guard",
                    "length refusal",
                    "completed readiness",
                    "pattern option borrow",
                    "absent pattern refusal",
                    "cache construction",
                    "input argument",
                    "hostname search",
                    "hostname result",
                    "cache default cleanup",
                    "borrowed callback local cleanup",
                    "borrowed callback environment cleanup",
                ]
            );
        }

        fn assert_format_callback_and_argument_paths(data: &FormatStackData) {
            for phase in [
                "uppercase callback",
                "uppercase callback cleanup",
                "input argument",
                "hostname search",
                "cache default cleanup",
            ] {
                let path = data.paths.iter().find(|path| path.phase == phase).unwrap();
                assert_eq!(
                    shape(path),
                    ["function", "operation", "callback", "operation"],
                    "{phase}"
                );
            }
            for phase in [
                "parser bytes argument",
                "parser output argument",
                "UUID parser",
                "UUID result",
            ] {
                let path = data.paths.iter().find(|path| path.phase == phase).unwrap();
                assert_eq!(shape(path), ["function", "operation"], "{phase}");
                assert!(path.decoded_buffer_live);
            }
            let input = data
                .paths
                .iter()
                .find(|path| path.phase == "input argument")
                .unwrap();
            assert!(input.hostname_cache_live);
            assert!(!input.active.iter().any(|frame| matches!(
                frame,
                FormatFrame::Operation(FormatSlot {
                    kind: FormatSlotKind::EngineSearch,
                    ..
                })
            )));
            assert_eq!(
                (
                    data.decoded.name,
                    data.decoded.element,
                    data.decoded.elements,
                    data.decoded.escapes
                ),
                ("decoded", "u8", 16, false)
            );
            assert_eq!(data.decoded.parser.callee, "uuid_simd :: parse_hyphenated");
            for phase in ["bytes setup", "uppercase callback", "uppercase refusal"] {
                assert!(
                    !data
                        .paths
                        .iter()
                        .find(|path| path.phase == phase)
                        .unwrap()
                        .decoded_buffer_live
                );
            }
        }

        fn assert_format_cleanup_and_target_slots(
            data: &FormatStackData,
            hostname: &operations::HostnameCacheLifecycle,
        ) {
            let drop = data
                .paths
                .iter()
                .find(|path| path.phase == "cache default cleanup")
                .unwrap();
            assert!(!drop.active.iter().any(|frame| matches!(
                frame,
                FormatFrame::Operation(FormatSlot {
                    kind: FormatSlotKind::EngineSearch | FormatSlotKind::HostnameInput,
                    ..
                })
            )));
            assert!(data.target_frames_unavailable);
            assert!(data.completed_hostname_cell_required);
            for path in &data.paths {
                for frame in &path.active {
                    if let FormatFrame::Operation(slot) = frame {
                        assert_eq!(slot.target_bytes, None);
                        assert_eq!(slot.target_binding, None);
                        assert_eq!(slot.exits, ["normal", "returned_error", "unwind"]);
                    }
                }
            }
            assert_eq!(data.cache_constructor, *hostname.constructor_call());
            assert_eq!(data.cache_search, *hostname.search_call());
            assert_eq!(
                data.cache_release_scope,
                operations::HostnameCacheReleaseScope::IsSomeAndThenClosureExit
            );
        }

        fn assert_format_dependency_profiles(data: &FormatStackData) {
            use FormatDependencyProfile as Profile;
            let last = data
                .paths
                .iter()
                .map(|path| {
                    let profile = match path.active.last().unwrap() {
                        FormatFrame::Operation(slot) => Some(slot.profile),
                        FormatFrame::Function(_) => None,
                        FormatFrame::Callback { .. } => panic!("no terminal opaque callback path"),
                    };
                    (path.phase, profile)
                })
                .collect::<Vec<_>>();
            assert_eq!(
                last,
                [
                    ("bytes setup", Some(Profile::FixedH)),
                    ("uppercase callback", Some(Profile::UuidAsciiE)),
                    (
                        "uppercase callback cleanup",
                        Some(Profile::BorrowedScalarCleanup)
                    ),
                    ("prefix cleanup", Some(Profile::BorrowedScalarCleanup)),
                    ("uppercase refusal", None),
                    ("decoded initialization", None),
                    ("parser bytes argument", Some(Profile::UuidViewHPlusT)),
                    ("parser output argument", Some(Profile::UuidViewHPlusT)),
                    ("UUID parser", Some(Profile::UuidParserU1)),
                    ("UUID result", Some(Profile::ResultEPlusT)),
                    ("UUID local cleanup", Some(Profile::BorrowedScalarCleanup)),
                    ("length guard", Some(Profile::FixedH)),
                    ("length refusal", None),
                    ("completed readiness", Some(Profile::CompletedReadH)),
                    ("pattern option borrow", Some(Profile::OptionAccessorA1)),
                    ("absent pattern refusal", Some(Profile::OptionShellA1)),
                    ("cache construction", Some(Profile::EngineP2)),
                    ("input argument", Some(Profile::InputHPlusT)),
                    ("hostname search", Some(Profile::EngineP1)),
                    ("hostname result", Some(Profile::OptionAccessorA1)),
                    ("cache default cleanup", Some(Profile::EngineP2)),
                    (
                        "borrowed callback local cleanup",
                        Some(Profile::BorrowedScalarCleanup)
                    ),
                    (
                        "borrowed callback environment cleanup",
                        Some(Profile::BorrowedScalarCleanup)
                    ),
                ]
            );
        }

        fn assert_format_evaluation_order(data: &FormatStackData) {
            let order = data
                .before
                .iter()
                .map(|(first, second)| {
                    (
                        first.function.as_str(),
                        first.callee.as_str(),
                        second.callee.as_str(),
                    )
                })
                .collect::<Vec<_>>();
            assert_eq!(
                order,
                [
                    ("formats::uuid", "bytes", "any"),
                    ("formats::uuid", "as_bytes", "as_out"),
                    ("formats::uuid", "as_out", "uuid_simd :: parse_hyphenated"),
                    ("formats::uuid", "uuid_simd :: parse_hyphenated", "is_ok"),
                    ("formats::hostname", "len", "as_ref"),
                    ("formats::hostname", "as_ref", "is_some_and"),
                    ("formats::hostname", "create_cache", "Input :: new"),
                    ("formats::hostname", "Input :: new", "earliest"),
                    ("formats::hostname", "earliest", "search_half_with"),
                    ("formats::hostname", "search_half_with", "is_some"),
                ]
            );
        }

        #[test]
        fn actual_format_census_refuses_missing_duplicate_relabelled_or_changed_rows() {
            let (uuid, hostname, original) = fixture();
            assert_eq!(
                format_stack_data(&uuid, &hostname, &original).map(|_| ()),
                Ok(())
            );
            let mut cases = Vec::new();
            let mut missing = original.clone();
            missing.get_mut("formats::uuid").unwrap().pop().unwrap();
            cases.push(missing);
            let mut duplicate = original.clone();
            let rows = duplicate.get_mut("formats::uuid").unwrap();
            let mut extra = rows[0].clone();
            extra.ordinal = rows.len();
            rows.push(extra);
            cases.push(duplicate);
            let mut relabelled = original.clone();
            relabelled.get_mut("formats::uuid").unwrap()[0].function =
                "formats::fake_uuid".to_owned();
            cases.push(relabelled);
            let mut receiver = original.clone();
            receiver.get_mut("formats::uuid").unwrap()[1].receiver = Some("fake_value".to_owned());
            cases.push(receiver);
            let mut argument = original.clone();
            let search = argument
                .get_mut("formats::hostname")
                .unwrap()
                .iter_mut()
                .find(|row| row.callee == "search_half_with")
                .unwrap();
            search.arguments[1] = "fake_input".to_owned();
            cases.push(argument);
            let mut ordinal = original.clone();
            ordinal.get_mut("formats::hostname").unwrap()[0].ordinal = 8;
            cases.push(ordinal);
            assert_eq!(cases.len(), 6);
            for changed in cases {
                assert_ne!(changed, original);
                assert_eq!(
                    format_stack_data(&uuid, &hostname, &changed),
                    Err(FormatStackRefusal::Census)
                );
            }
        }

        #[test]
        fn original_format_import_and_initializer_bindings_refuse_drift() {
            let syntax = source_syntax::parse_file(format_source_fixture()).unwrap();
            assert_eq!(derive_source(&syntax).map(|_| ()), Ok(()));
            let mut checked = 0_usize;
            for mutation in [
                "uuid_import",
                "regex_import",
                "extra_root_import",
                "initializer",
                "pattern_type",
                "extra_trait",
            ] {
                let mut changed = syntax.clone();
                edit_bindings(&mut changed, mutation);
                assert_ne!(
                    source_syntax::tokens(&changed),
                    source_syntax::tokens(&syntax)
                );
                let expected = match mutation {
                    "uuid_import" | "regex_import" | "extra_root_import" => {
                        operations::FormatSourceBindingRefusal::Imports
                    }
                    "initializer" => operations::FormatSourceBindingRefusal::Initializers,
                    "pattern_type" | "extra_trait" => {
                        operations::FormatSourceBindingRefusal::Declarations
                    }
                    _ => panic!("closed fixture edit roster"),
                };
                assert_eq!(
                    derive_source(&changed),
                    Err(FormatStackRefusal::Source(expected)),
                    "{mutation}"
                );
                checked = checked
                    .checked_add(1_usize)
                    .expect("six literal format controls");
            }
            assert_eq!(checked, 6_usize);
        }

        fn derive_source(syntax: &syn::File) -> Result<FormatStackData, FormatStackRefusal> {
            let bytes = source_syntax::tokens(syntax);
            let inspected = operations::inspect_current_formats(bytes.as_bytes())
                .map_err(|_error| FormatStackRefusal::Body)?;
            let uuid = inspected.uuid.map_err(|_error| {
                FormatStackRefusal::Source(operations::FormatSourceBindingRefusal::UuidBody)
            })?;
            let hostname = operations::current_hostname_cache_lifecycle(bytes.as_bytes())
                .map_err(|_error| FormatStackRefusal::Body)?;
            format_stack_data(&uuid, &hostname, &inspected.functions)
        }

        fn edit_bindings(syntax: &mut syn::File, mutation: &str) {
            if mutation == "extra_root_import" {
                syntax.items.push(syn::parse_quote!(
                    use fake_uuid::uuid_simd;
                ));
                return;
            }
            let module = syntax
                .items
                .iter_mut()
                .find_map(|item| {
                    if let syn::Item::Mod(module) = item
                        && module.ident == "formats"
                    {
                        Some(module)
                    } else {
                        None
                    }
                })
                .unwrap();
            let (_, items) = module.content.as_mut().unwrap();
            match mutation {
                "uuid_import" => {
                    let selected = items.iter_mut().find(|item| matches!(item,
                        syn::Item::Use(import) if source_syntax::tokens(import).contains("uuid_simd"))).unwrap();
                    *selected = syn::parse_quote!(
                        use uuid_simd::AsOut as fake_AsOut;
                    );
                }
                "regex_import" => {
                    let selected = items.iter_mut().find(|item| matches!(item,
                        syn::Item::Use(import) if source_syntax::tokens(import).contains("regex_automata"))).unwrap();
                    *selected = syn::parse_quote!(
                        use fake_regex::{Input, MatchKind, meta::Regex, util::syntax};
                    );
                }
                "initializer" => {
                    let selected = items
                        .iter_mut()
                        .find_map(|item| {
                            if let syn::Item::Fn(function) = item
                                && function.sig.ident == "initialize"
                            {
                                Some(function)
                            } else {
                                None
                            }
                        })
                        .unwrap();
                    selected.block = syn::parse_quote!({ true });
                }
                "pattern_type" => {
                    let selected = items
                        .iter_mut()
                        .find_map(|item| {
                            if let syn::Item::Static(pattern) = item
                                && pattern.ident == "HOSTNAME_PATTERN"
                            {
                                Some(pattern)
                            } else {
                                None
                            }
                        })
                        .unwrap();
                    selected.ty = syn::parse_quote!(Option<Regex>);
                }
                "extra_trait" => items.push(syn::parse_quote!(
                    trait FakeAsOut {
                        fn as_out(&mut self);
                    }
                )),
                _ => panic!("closed fixture edit roster"),
            }
        }
    }
}

#[cfg(test)]
pub(in crate::schema_validation) use native_budget::{
    CallbackFrame as CoordinatorCallbackFrame, CallbackPath as CoordinatorCallbackPath,
    CallbackSite as CoordinatorCallbackSite, CallbackSlot as CoordinatorCallbackSlot,
};

// Semantic source DATA from the canonical Recipe. The existing resolver must
// check the public initializer's exact forwarding body; it is not a lowered
// root and cannot be reconstructed from this private-body projection.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum GeneratedReadinessRefusal {
    Owner,
    Body,
    Accumulator,
    Cell,
    Coverage,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct GeneratedCellForce {
    pub program: String,
    pub update: Site,
    pub predicate: Site,
    pub read: Site,
    pub original_cell: model::Binding,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct GeneratedReadinessSource {
    pub marker: String,
    pub function: usize,
    pub identity: String,
    pub declared_programs: Vec<String>,
    pub original_body: Op,
    pub accumulator: model::Binding,
    pub initialized_true: Site,
    pub returned: Site,
    // Source order is retained. Every update is eager &=, so all these cells
    // are forced even when an earlier pattern initialization returned None.
    pub forced: Vec<GeneratedCellForce>,
}

fn readiness_owner<'a>(
    recipe: &'a Recipe,
    marker: &str,
) -> Result<(usize, &'a model::Function, &'a [String]), GeneratedReadinessRefusal> {
    let identity = format!("__{}_impl::initialize_regexes", marker.to_lowercase());
    let mut initializers = recipe.initialization.iter();
    let (initializer, programs) = initializers
        .next()
        .ok_or(GeneratedReadinessRefusal::Owner)?;
    if initializers.next().is_some() || marker.is_empty() || initializer.as_str() != identity {
        return Err(GeneratedReadinessRefusal::Owner);
    }
    let mut found = recipe
        .functions
        .iter()
        .filter(|(_, function)| function.identity == identity);
    let (id, function) = found.next().ok_or(GeneratedReadinessRefusal::Owner)?;
    if found.next().is_some()
        || function.result != model::Ty::Bool
        || !function.parameters.is_empty()
    {
        return Err(GeneratedReadinessRefusal::Owner);
    }
    let scope = identity
        .rsplit_once("::")
        .ok_or(GeneratedReadinessRefusal::Owner)?
        .0;
    let mut names = BTreeSet::new();
    for program in programs {
        let Some((owner, symbol)) = program.rsplit_once("::") else {
            return Err(GeneratedReadinessRefusal::Owner);
        };
        if owner != scope || symbol.is_empty() || !names.insert(program.as_str()) {
            return Err(GeneratedReadinessRefusal::Owner);
        }
    }
    Ok((*id, function, programs.as_slice()))
}

fn readiness_accumulator<'a>(
    first: &'a Op,
    locals: &[model::Binding],
) -> Result<(&'a model::Binding, &'a Op), GeneratedReadinessRefusal> {
    let Kind::Bind {
        pattern: model::Pattern::Binding(name),
        bindings,
        value,
    } = &first.kind
    else {
        return Err(GeneratedReadinessRefusal::Accumulator);
    };
    let [binding] = bindings.as_slice() else {
        return Err(GeneratedReadinessRefusal::Accumulator);
    };
    if first.value.ty != model::Ty::Unit
        || locals != bindings.as_slice()
        || binding.ty != model::Ty::Bool
        || binding.borrowed
        || binding.place != *name
        || binding.declaration.as_ref() != Some(&first.site)
        || binding.origin != value.value.origin
        || value.value.ty != model::Ty::Bool
        || value.value.borrowed
        || value.value.declaration.is_some()
        || value.value.origin != model::Origin::Temporary(value.site.clone())
        || !matches!(value.kind, Kind::Value(model::Atom::Bool(true)))
    {
        return Err(GeneratedReadinessRefusal::Accumulator);
    }
    Ok((binding, value))
}

fn readiness_probe(
    update: &Op,
    accumulator: &model::Binding,
) -> Result<GeneratedCellForce, GeneratedReadinessRefusal> {
    let Kind::Evaluate(model::Action::AndAssign(target), operands) = &update.kind else {
        return Err(GeneratedReadinessRefusal::Accumulator);
    };
    let [left, predicate] = operands.as_slice() else {
        return Err(GeneratedReadinessRefusal::Accumulator);
    };
    if update.value.ty != model::Ty::Unit
        || target != accumulator
        || left.value != *accumulator
        || !matches!(left.kind, Kind::Value(model::Atom::Place))
    {
        return Err(GeneratedReadinessRefusal::Accumulator);
    }
    let Kind::Primitive {
        lemma: Primitive::ValueAccess,
        callee,
        receiver: Some(option),
        arguments,
        source_calls,
    } = &predicate.kind
    else {
        return Err(GeneratedReadinessRefusal::Cell);
    };
    let [read] = arguments.as_slice() else {
        return Err(GeneratedReadinessRefusal::Cell);
    };
    let option_type = model::Ty::Option(Box::new(model::Ty::Regex));
    if callee != "Option(Regex)::is_some"
        || !source_calls.is_empty()
        || option.ty != option_type
        || !option.borrowed
        || *option != read.value
        || predicate.value.ty != model::Ty::Bool
        || predicate.value.borrowed
        || predicate.value.origin != option.origin
        || predicate.value.place != option.place
        || predicate.value.declaration.is_some()
    {
        return Err(GeneratedReadinessRefusal::Cell);
    }
    let cell = readiness_cell(read)?;
    let model::Origin::Static(program) = &cell.origin else {
        return Err(GeneratedReadinessRefusal::Cell);
    };
    Ok(GeneratedCellForce {
        program: program.clone(),
        update: update.site.clone(),
        predicate: predicate.site.clone(),
        read: read.site.clone(),
        original_cell: cell.clone(),
    })
}

fn readiness_cell(read: &Op) -> Result<&model::Binding, GeneratedReadinessRefusal> {
    let Kind::Primitive {
        lemma: Primitive::Readiness,
        callee,
        receiver: Some(cell),
        arguments,
        source_calls,
    } = &read.kind
    else {
        return Err(GeneratedReadinessRefusal::Cell);
    };
    let [source] = arguments.as_slice() else {
        return Err(GeneratedReadinessRefusal::Cell);
    };
    let model::Origin::Static(program) = &cell.origin else {
        return Err(GeneratedReadinessRefusal::Cell);
    };
    let ty = model::Ty::LazyRegex(program.clone());
    if !source_calls.is_empty()
        || cell.ty != ty
        || !cell.borrowed
        || cell.declaration.is_some()
        || cell.place.is_empty()
        || source.value != *cell
        || !matches!(source.kind, Kind::Value(model::Atom::Place))
        || callee != &format!("{ty:?}::as_ref")
        || read.value.ty != model::Ty::Option(Box::new(model::Ty::Regex))
        || !read.value.borrowed
        || read.value.origin != cell.origin
        || read.value.place != cell.place
        || read.value.declaration.is_some()
    {
        return Err(GeneratedReadinessRefusal::Cell);
    }
    Ok(cell)
}

fn check_readiness_sites(body: &Op, id: usize) -> Result<(), GeneratedReadinessRefusal> {
    let mut sites = BTreeSet::new();
    model::walk(body, &mut |op| {
        if op.site.function != id || !sites.insert(op.site.clone()) {
            return Err(operations::Refusal::UnsupportedSource);
        }
        Ok(())
    })
    .map_err(|_error| GeneratedReadinessRefusal::Body)
}

fn forced_readiness_cells(
    updates: &[Op],
    accumulator: &model::Binding,
    programs: &[String],
) -> Result<Vec<GeneratedCellForce>, GeneratedReadinessRefusal> {
    let mut seen = BTreeSet::new();
    let mut forced = Vec::new();
    for update in updates {
        let probe = readiness_probe(update, accumulator)?;
        if !seen.insert(probe.program.clone()) {
            return Err(GeneratedReadinessRefusal::Coverage);
        }
        forced.push(probe);
    }
    if seen != programs.iter().cloned().collect::<BTreeSet<_>>() {
        return Err(GeneratedReadinessRefusal::Coverage);
    }
    Ok(forced)
}

pub(in crate::schema_validation) fn generated_cell_readiness_source(
    recipe: &Recipe,
    marker: &str,
) -> Result<GeneratedReadinessSource, GeneratedReadinessRefusal> {
    let (id, function, programs) = readiness_owner(recipe, marker)?;
    let Kind::Scope {
        label: None,
        steps,
        locals,
    } = &function.body.kind
    else {
        return Err(GeneratedReadinessRefusal::Body);
    };
    let (first, rest) = steps.split_first().ok_or(GeneratedReadinessRefusal::Body)?;
    let (returned, updates) = rest.split_last().ok_or(GeneratedReadinessRefusal::Body)?;
    let (accumulator, initialized) = readiness_accumulator(first, locals)?;
    if function.body.value.ty != model::Ty::Bool
        || returned.value != *accumulator
        || !matches!(returned.kind, Kind::Value(model::Atom::Place))
    {
        return Err(GeneratedReadinessRefusal::Accumulator);
    }
    check_readiness_sites(&function.body, id)?;
    let forced = forced_readiness_cells(updates, accumulator, programs)?;
    Ok(GeneratedReadinessSource {
        marker: marker.to_owned(),
        function: id,
        identity: function.identity.clone(),
        declared_programs: programs.to_vec(),
        original_body: function.body.clone(),
        accumulator: accumulator.clone(),
        initialized_true: initialized.site.clone(),
        returned: returned.site.clone(),
        forced,
    })
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum FrameKey {
    Function(usize),
    Callback(Site),
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct FrameSlot {
    key: FrameKey,
    bytes: Option<FrameBytes>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CallEdge {
    site: Site,
    target: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum DutyKind {
    Primitive(Primitive, String),
    Service(ServiceBinding),
    Cleanup,
    CacheDrop { field: String, program: String },
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct StackDuty {
    site: Site,
    kind: DutyKind,
}

// Every possible function/callback entry and opaque call is a separate path.
// Calls are the entry sites between adjacent frames; opaque duties retain
// active protocol boundaries but do not invent their missing library frames.
#[derive(Clone, Debug, Eq, PartialEq)]
struct ActivePath {
    frames: Vec<FrameKey>,
    calls: Vec<Site>,
    duties: Vec<StackDuty>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct StackShape {
    roots: Vec<usize>,
    frames: Vec<FrameSlot>,
    calls: Vec<CallEdge>,
    paths: Vec<ActivePath>,
    duties: Vec<StackDuty>,
}

// Per-field returned-None paths only. The fields retain initialization order,
// not a destruction-order claim. Ordinary unwind has its own source region.
#[derive(Clone, Debug, Eq, PartialEq)]
struct PartialCleanupPath {
    initializer: Site,
    early_return: Site,
    path: ActivePath,
    initialized_fields: Vec<String>,
    // Every activation is required, but drops are serial, not nested frames.
    cache_drops: Vec<ActivePath>,
}

// At this point the throwing argument/constructor has unwound. Only our
// factory frames remain; completed sibling drops are serial alternatives.
#[derive(Clone, Debug, Eq, PartialEq)]
struct UnwindCleanupPath {
    region: Site,
    retained: ActivePath,
    cache_drops: Vec<ActivePath>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum CacheCleanupKind {
    ReturnedNone,
    Unwind,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CacheCleanupDuty {
    pub field: String,
    pub program: String,
    pub site: Site,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CacheCleanupPath {
    pub kind: CacheCleanupKind,
    pub initializer: Option<Site>,
    pub trigger: Site,
    pub initialized_fields: Vec<String>,
    pub drops: Vec<CacheCleanupDuty>,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::schema_validation) enum SourceDependencyPhase {
    Operation,
    ReturnedNone { trigger: Site },
    Unwind { trigger: Site },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum SourceDependencyOperation {
    Primitive {
        primitive: Primitive,
        callee: String,
    },
    Service(ServiceBinding),
    CacheDrop {
        field: String,
        program: String,
    },
}

// Source identity for a whole-operation target slot. No target bytes or target
// receipt are implied by retaining this dependency-side boundary.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct SourceDependencyStackBoundary {
    pub site: Site,
    pub phase: SourceDependencyPhase,
    pub operation: SourceDependencyOperation,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum SourceStackFrame {
    Function(usize),
    Callback(Site),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum SourceStackDutyKind {
    Primitive {
        primitive: Primitive,
        callee: String,
    },
    Service(ServiceBinding),
    Cleanup,
    CacheDrop {
        field: String,
        program: String,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct SourceStackDuty {
    pub site: Site,
    pub kind: SourceStackDutyKind,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct SourceStackActivePath {
    pub frames: Vec<SourceStackFrame>,
    pub calls: Vec<Site>,
    pub duties: Vec<SourceStackDuty>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct SourceStackCallEdge {
    pub site: Site,
    pub target: usize,
}

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum Refusal {
    MissingCallee(usize),
    Cycle(usize),
    PartialCleanup,
    UnwindSource,
    UnwindShape,
    DuplicateDependencyBoundary,
}

// Owned partial source projections. This is not a frame-byte fact or a
// whole-stack completion capability, and has no deserializing constructor.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct GeneratedStackData {
    shape: StackShape,
    partial_cleanup: Vec<PartialCleanupPath>,
    unwind_cleanup: Vec<UnwindCleanupPath>,
}

impl GeneratedStackData {
    pub(in crate::schema_validation) fn roots(&self) -> &[usize] {
        &self.shape.roots
    }

    pub(in crate::schema_validation) fn function_frames(&self) -> impl Iterator<Item = usize> {
        self.shape
            .frames
            .iter()
            .filter_map(|frame| match &frame.key {
                FrameKey::Function(id) => Some(*id),
                FrameKey::Callback(_) => None,
            })
    }

    pub(in crate::schema_validation) fn source_call_edges(&self) -> Vec<SourceStackCallEdge> {
        self.shape
            .calls
            .iter()
            .map(|edge| SourceStackCallEdge {
                site: edge.site.clone(),
                target: edge.target,
            })
            .collect()
    }

    pub(in crate::schema_validation) fn source_active_paths(&self) -> Vec<SourceStackActivePath> {
        self.shape
            .paths
            .iter()
            .map(|path| SourceStackActivePath {
                frames: path
                    .frames
                    .iter()
                    .map(|frame| match frame {
                        FrameKey::Function(id) => SourceStackFrame::Function(*id),
                        FrameKey::Callback(site) => SourceStackFrame::Callback(site.clone()),
                    })
                    .collect(),
                calls: path.calls.clone(),
                duties: path.duties.iter().map(source_stack_duty).collect(),
            })
            .collect()
    }

    pub(in crate::schema_validation) fn target_frames_unavailable(&self) -> bool {
        self.shape.frames.iter().all(|frame| frame.bytes.is_none())
    }

    pub(in crate::schema_validation) fn source_dependency_stack_boundaries(
        &self,
    ) -> Result<Vec<SourceDependencyStackBoundary>, Refusal> {
        let mut boundaries = self
            .shape
            .duties
            .iter()
            .filter_map(|duty| {
                let operation = match &duty.kind {
                    DutyKind::Primitive(primitive, callee) => {
                        SourceDependencyOperation::Primitive {
                            primitive: *primitive,
                            callee: callee.clone(),
                        }
                    }
                    DutyKind::Service(binding) => {
                        SourceDependencyOperation::Service(binding.clone())
                    }
                    DutyKind::CacheDrop { field, program } => {
                        SourceDependencyOperation::CacheDrop {
                            field: field.clone(),
                            program: program.clone(),
                        }
                    }
                    DutyKind::Cleanup => return None,
                };
                Some(SourceDependencyStackBoundary {
                    site: duty.site.clone(),
                    phase: SourceDependencyPhase::Operation,
                    operation,
                })
            })
            .collect::<Vec<_>>();

        for path in self.cache_cleanup_paths()? {
            let phase = match path.kind {
                CacheCleanupKind::ReturnedNone => SourceDependencyPhase::ReturnedNone {
                    trigger: path.trigger.clone(),
                },
                CacheCleanupKind::Unwind => SourceDependencyPhase::Unwind {
                    trigger: path.trigger.clone(),
                },
            };
            for drop in path.drops {
                boundaries.push(SourceDependencyStackBoundary {
                    site: drop.site,
                    phase: phase.clone(),
                    operation: SourceDependencyOperation::CacheDrop {
                        field: drop.field,
                        program: drop.program,
                    },
                });
            }
        }
        let mut identities: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for boundary in &boundaries {
            // Nested dependency entries deliberately retain the original
            // lexical Site. Their distinct operations still need separate slots.
            let operations = identities
                .entry((boundary.site.clone(), boundary.phase.clone()))
                .or_default();
            if operations.contains(&&boundary.operation) {
                return Err(Refusal::DuplicateDependencyBoundary);
            }
            operations.push(&boundary.operation);
        }
        Ok(boundaries)
    }

    pub(in crate::schema_validation) fn cache_cleanup_paths(
        &self,
    ) -> Result<Vec<CacheCleanupPath>, Refusal> {
        let mut paths = Vec::new();
        for partial in &self.partial_cleanup {
            paths.push(CacheCleanupPath {
                kind: CacheCleanupKind::ReturnedNone,
                initializer: Some(partial.initializer.clone()),
                trigger: partial.early_return.clone(),
                initialized_fields: partial.initialized_fields.clone(),
                drops: cache_cleanup_duties(&partial.cache_drops)?,
            });
        }
        for unwind in &self.unwind_cleanup {
            let drops = cache_cleanup_duties(&unwind.cache_drops)?;
            let initialized_fields = drops.iter().map(|drop| drop.field.clone()).collect();
            paths.push(CacheCleanupPath {
                kind: CacheCleanupKind::Unwind,
                initializer: None,
                trigger: unwind.region.clone(),
                initialized_fields,
                drops,
            });
        }
        Ok(paths)
    }
}

fn source_stack_duty(duty: &StackDuty) -> SourceStackDuty {
    let kind = match &duty.kind {
        DutyKind::Primitive(primitive, callee) => SourceStackDutyKind::Primitive {
            primitive: *primitive,
            callee: callee.clone(),
        },
        DutyKind::Service(binding) => SourceStackDutyKind::Service(binding.clone()),
        DutyKind::Cleanup => SourceStackDutyKind::Cleanup,
        DutyKind::CacheDrop { field, program } => SourceStackDutyKind::CacheDrop {
            field: field.clone(),
            program: program.clone(),
        },
    };
    SourceStackDuty {
        site: duty.site.clone(),
        kind,
    }
}

fn cache_cleanup_duties(paths: &[ActivePath]) -> Result<Vec<CacheCleanupDuty>, Refusal> {
    paths
        .iter()
        .map(|path| {
            let [duty] = path.duties.as_slice() else {
                return Err(Refusal::PartialCleanup);
            };
            let DutyKind::CacheDrop { field, program } = &duty.kind else {
                return Err(Refusal::PartialCleanup);
            };
            Ok(CacheCleanupDuty {
                field: field.clone(),
                program: program.clone(),
                site: duty.site.clone(),
            })
        })
        .collect()
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct DispatchCall {
    source: OriginalCall,
    generated_root: usize,
}

// Conditional source composition: the dispatcher remains active around each
// referenced generated root and each serial local release. Whole helper
// protocols, outer caller composition and target frame bytes remain required.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct GeneratedDispatchStackData {
    owner: String,
    marker: String,
    dispatcher: String,
    forwarding: OriginalCall,
    frame: Option<FrameBytes>,
    calls: [DispatchCall; 2],
    // Actual arms are listed only after their exact local-cache lifetime
    // shape has been recognized from the dispatcher AST.
    release_roster: Vec<(String, String)>,
}

impl GeneratedDispatchStackData {
    pub(in crate::schema_validation) fn dispatcher_identity(&self) -> &str {
        &self.dispatcher
    }

    pub(in crate::schema_validation) fn association(&self) -> (&str, &str, [usize; 2]) {
        (
            &self.owner,
            &self.marker,
            self.calls.each_ref().map(|call| call.generated_root),
        )
    }

    pub(in crate::schema_validation) fn caller_forwarding(&self) -> &OriginalCall {
        &self.forwarding
    }

    pub(in crate::schema_validation) fn root_calls(&self) -> [OriginalCall; 2] {
        self.calls.each_ref().map(|call| call.source.clone())
    }

    pub(in crate::schema_validation) fn caller_frame_unavailable(&self) -> bool {
        self.frame.is_none()
    }

    pub(in crate::schema_validation) fn release_roster(
        &self,
    ) -> impl ExactSizeIterator<Item = (&str, &str)> {
        self.release_roster
            .iter()
            .map(|(owner, marker)| (owner.as_str(), marker.as_str()))
    }
}

struct DispatchCalls {
    selected: [OriginalCall; 2],
    release_roster: Vec<(String, String)>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum DispatchRefusal {
    Owner,
    MissingDispatcher,
    DuplicateDispatcher,
    CallShape,
    HeaderShape,
    MatchShape,
    ArmSet,
    ArmShape,
    ArmCalls,
    CallSequence,
    Root,
    Lifecycle,
}

// The caller authenticates the unchanged auxiliary syntax with CheckedBodies
// before and after this join. The existing C/I grammar owns dispatch semantics;
// this adds no Rust parser, dependency cost model or source capability.
pub(in crate::schema_validation) fn generated_dispatch_stack_data(
    recipe: &Recipe,
    schedule: &OwnerSchedule,
    graph: &Value,
    owner: &str,
    marker: &str,
    forwarding: &OriginalCall,
    auxiliary: &[syn::Item],
) -> Result<GeneratedDispatchStackData, DispatchRefusal> {
    let declarations = dispatch_declarations(graph, owner, marker)?;
    check_validation_forwarding(forwarding)?;
    let dispatcher = dispatch_function(auxiliary)?;
    let calls = dispatch_calls(dispatcher, &declarations, owner)?;
    let roots = schedule.roots();
    check_dispatch_roots(recipe, roots, marker)?;
    schedule
        .generated_field_lifecycle(recipe)
        .map_err(|_error| DispatchRefusal::Lifecycle)?;
    Ok(GeneratedDispatchStackData {
        owner: owner.to_owned(),
        marker: marker.to_owned(),
        dispatcher: "validate_native".to_owned(),
        forwarding: forwarding.clone(),
        frame: None,
        calls: [
            DispatchCall {
                source: calls.selected[0].clone(),
                generated_root: roots.0,
            },
            DispatchCall {
                source: calls.selected[1].clone(),
                generated_root: roots.1,
            },
        ],
        release_roster: calls.release_roster,
    })
}

fn dispatch_declarations(
    graph: &Value,
    owner: &str,
    marker: &str,
) -> Result<Vec<(String, String)>, DispatchRefusal> {
    let rows = graph
        .get("declarations")
        .and_then(Value::as_array)
        .filter(|rows| !rows.is_empty())
        .ok_or(DispatchRefusal::Owner)?;
    let mut declarations = Vec::with_capacity(rows.len());
    let mut owners = BTreeSet::new();
    let mut markers = BTreeSet::new();
    let mut selected = 0_usize;
    for row in rows {
        let row_owner = row
            .get("owner")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .ok_or(DispatchRefusal::Owner)?;
        let row_marker = row
            .get("marker")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .ok_or(DispatchRefusal::Owner)?;
        syn::parse_str::<syn::Ident>(row_marker).map_err(|_error| DispatchRefusal::Owner)?;
        if !owners.insert(row_owner.to_owned()) || !markers.insert(row_marker.to_owned()) {
            return Err(DispatchRefusal::Owner);
        }
        if row_owner == owner && row_marker == marker {
            selected = selected.checked_add(1).ok_or(DispatchRefusal::Owner)?;
        }
        declarations.push((row_owner.to_owned(), row_marker.to_owned()));
    }
    if selected != 1 {
        return Err(DispatchRefusal::Owner);
    }
    Ok(declarations)
}

fn check_validation_forwarding(forwarding: &OriginalCall) -> Result<(), DispatchRefusal> {
    let source: syn::ItemFn = syn::parse_quote! {
        fn validate_native(owner: &str, value: &Value) -> Option<bool> {
            generated::validate_native(owner, value)
        }
    };
    let calls = operations::source_syntax::original_calls("validate_native", &source.block);
    let [expected] = calls.as_slice() else {
        return Err(DispatchRefusal::CallShape);
    };
    if forwarding != expected {
        return Err(DispatchRefusal::CallShape);
    }
    Ok(())
}

fn dispatch_function(auxiliary: &[syn::Item]) -> Result<&syn::ItemFn, DispatchRefusal> {
    let mut matching = auxiliary.iter().filter_map(|item| {
        if let syn::Item::Fn(function) = item
            && function.sig.ident == "validate_native"
        {
            Some(function)
        } else {
            None
        }
    });
    let function = matching.next().ok_or(DispatchRefusal::MissingDispatcher)?;
    if matching.next().is_some() {
        return Err(DispatchRefusal::DuplicateDispatcher);
    }
    Ok(function)
}

fn dispatch_calls(
    function: &syn::ItemFn,
    declarations: &[(String, String)],
    owner: &str,
) -> Result<DispatchCalls, DispatchRefusal> {
    if !dispatch_header_matches(function) {
        return Err(DispatchRefusal::HeaderShape);
    }
    let [syn::Stmt::Expr(syn::Expr::Match(dispatch), None)] = function.block.stmts.as_slice()
    else {
        return Err(DispatchRefusal::MatchShape);
    };
    if !dispatch.attrs.is_empty() || operations::source_syntax::tokens(&dispatch.expr) != "owner" {
        return Err(DispatchRefusal::MatchShape);
    }
    let Some((fallback, actual_arms)) = dispatch.arms.split_last() else {
        return Err(DispatchRefusal::ArmSet);
    };
    let expected_fallback: syn::Arm = syn::parse_quote!(_ => None,);
    if actual_arms.len() != declarations.len()
        || operations::source_syntax::tokens(fallback)
            != operations::source_syntax::tokens(&expected_fallback)
    {
        return Err(DispatchRefusal::ArmSet);
    }
    let markers_by_owner = declarations
        .iter()
        .map(|(row_owner, row_marker)| (row_owner.as_str(), row_marker.as_str()))
        .collect::<BTreeMap<_, _>>();
    if markers_by_owner.len() != declarations.len() {
        return Err(DispatchRefusal::ArmSet);
    }
    let mut offset = 0_usize;
    let mut selected = None;
    let mut flattened = Vec::new();
    let mut covered_calls = Vec::new();
    let mut seen = BTreeSet::new();
    let mut release_roster = Vec::new();
    for arm in actual_arms {
        let row_owner = dispatch_arm_owner(arm)?;
        let row_marker = markers_by_owner
            .get(row_owner.as_str())
            .ok_or(DispatchRefusal::ArmShape)?;
        if !seen.insert(row_owner.clone()) {
            return Err(DispatchRefusal::ArmSet);
        }
        check_dispatch_arm(arm, &row_owner, row_marker)?;
        release_roster.push((row_owner.clone(), (*row_marker).to_owned()));
        let syn::Expr::Block(block) = arm.body.as_ref() else {
            return Err(DispatchRefusal::ArmCalls);
        };
        let local = operations::source_syntax::original_calls("validate_native", &block.block);
        if local.len() != 3 {
            return Err(DispatchRefusal::ArmCalls);
        }
        let mut group = Vec::with_capacity(local.len());
        for mut call in local {
            call.ordinal = offset
                .checked_add(call.ordinal)
                .ok_or(DispatchRefusal::CallSequence)?;
            group.push(call);
        }
        if row_owner == owner {
            let [factory, _, validation] = group.as_slice() else {
                return Err(DispatchRefusal::ArmCalls);
            };
            selected = Some([factory.clone(), validation.clone()]);
        }
        offset = offset
            .checked_add(group.len())
            .ok_or(DispatchRefusal::CallSequence)?;
        for ordinal in [0, 2] {
            let call = group.get(ordinal).ok_or(DispatchRefusal::CallSequence)?;
            covered_calls.push((call.expression.clone(), 0));
        }
        flattened.extend(group);
    }
    if seen.len() != markers_by_owner.len()
        || markers_by_owner
            .keys()
            .any(|row_owner| !seen.contains(*row_owner))
    {
        return Err(DispatchRefusal::ArmSet);
    }
    if flattened != operations::source_syntax::original_calls("validate_native", &function.block) {
        return Err(DispatchRefusal::CallSequence);
    }
    if !calls_have_stack_coverage(&flattened, &covered_calls, &[]) {
        return Err(DispatchRefusal::CallSequence);
    }
    release_roster.sort();
    Ok(DispatchCalls {
        selected: selected.ok_or(DispatchRefusal::Owner)?,
        release_roster,
    })
}

fn dispatch_arm_owner(arm: &syn::Arm) -> Result<String, DispatchRefusal> {
    let syn::Pat::Lit(pattern) = &arm.pat else {
        return Err(DispatchRefusal::ArmShape);
    };
    let syn::Lit::Str(owner) = &pattern.lit else {
        return Err(DispatchRefusal::ArmShape);
    };
    Ok(owner.value())
}

fn dispatch_header_matches(function: &syn::ItemFn) -> bool {
    let [attribute] = function.attrs.as_slice() else {
        return false;
    };
    let expected_attribute: syn::Attribute = syn::parse_quote!(#[cfg(not(target_arch = "wasm32"))]);
    let expected_visibility: syn::Visibility = syn::parse_quote!(pub(super));
    let expected_signature: syn::Signature = syn::parse_quote! {
        fn validate_native(owner: &str, value: &serde_json::Value) -> Option<bool>
    };
    operations::source_syntax::tokens(attribute)
        == operations::source_syntax::tokens(&expected_attribute)
        && operations::source_syntax::tokens(&function.vis)
            == operations::source_syntax::tokens(&expected_visibility)
        && operations::source_syntax::tokens(&function.sig)
            == operations::source_syntax::tokens(&expected_signature)
}

// The exact two-statement arm keeps a successfully created cache local to its
// block; `?` exits before a binding exists, and validation only borrows it.
// Rust drops that local on normal block exit and on unwind.
fn check_dispatch_arm(arm: &syn::Arm, owner: &str, marker: &str) -> Result<(), DispatchRefusal> {
    let marker_ident =
        syn::parse_str::<syn::Ident>(marker).map_err(|_error| DispatchRefusal::Owner)?;
    let syn::Pat::Lit(owner_pattern) = &arm.pat else {
        return Err(DispatchRefusal::ArmShape);
    };
    if !arm.attrs.is_empty()
        || !owner_pattern.attrs.is_empty()
        || !matches!(&owner_pattern.lit, syn::Lit::Str(value) if value.value() == owner)
    {
        return Err(DispatchRefusal::ArmShape);
    }
    let syn::Expr::Block(block) = arm.body.as_ref() else {
        return Err(DispatchRefusal::ArmShape);
    };
    if !block.attrs.is_empty() || block.label.is_some() {
        return Err(DispatchRefusal::ArmShape);
    }
    let [cache, result] = block.block.stmts.as_slice() else {
        return Err(DispatchRefusal::ArmShape);
    };
    let cache_path: syn::Path = syn::parse_quote!(#marker_ident::new_search_cache);
    let validation_path: syn::Path = syn::parse_quote!(#marker_ident::is_valid);
    if !cache_initialization_matches(cache, &cache_path)
        || !validation_result_matches(result, &validation_path)
    {
        return Err(DispatchRefusal::ArmShape);
    }
    Ok(())
}

fn cache_initialization_matches(statement: &syn::Stmt, expected_path: &syn::Path) -> bool {
    let syn::Stmt::Local(local) = statement else {
        return false;
    };
    let syn::Pat::Ident(binding) = &local.pat else {
        return false;
    };
    let Some(initializer) = &local.init else {
        return false;
    };
    let syn::Expr::Try(try_expression) = initializer.expr.as_ref() else {
        return false;
    };
    let syn::Expr::Call(call) = try_expression.expr.as_ref() else {
        return false;
    };
    local.attrs.is_empty()
        && binding.attrs.is_empty()
        && binding.by_ref.is_none()
        && binding.mutability.is_some()
        && binding.ident == "cache"
        && binding.subpat.is_none()
        && initializer.diverge.is_none()
        && try_expression.attrs.is_empty()
        && call.attrs.is_empty()
        && call.args.is_empty()
        && expression_path_matches(&call.func, expected_path)
}

fn validation_result_matches(statement: &syn::Stmt, expected_path: &syn::Path) -> bool {
    let syn::Stmt::Expr(expression, None) = statement else {
        return false;
    };
    let syn::Expr::Call(some_call) = expression else {
        return false;
    };
    let Some(validation_expression) = some_call.args.first() else {
        return false;
    };
    let syn::Expr::Call(validation_call) = validation_expression else {
        return false;
    };
    let mut arguments = validation_call.args.iter();
    let (Some(value_expression), Some(cache_expression)) = (arguments.next(), arguments.next())
    else {
        return false;
    };
    let syn::Expr::Path(value_path) = value_expression else {
        return false;
    };
    let syn::Expr::Reference(cache_reference) = cache_expression else {
        return false;
    };
    let syn::Expr::Path(cache_name) = cache_reference.expr.as_ref() else {
        return false;
    };
    some_call.attrs.is_empty()
        && expression_path_matches(&some_call.func, &syn::parse_quote!(Some))
        && some_call.args.len() == 1
        && validation_call.attrs.is_empty()
        && validation_call.args.len() == 2
        && arguments.next().is_none()
        && expression_path_matches(&validation_call.func, expected_path)
        && value_path.attrs.is_empty()
        && value_path.qself.is_none()
        && value_path.path.is_ident("value")
        && cache_reference.attrs.is_empty()
        && cache_reference.mutability.is_some()
        && cache_name.attrs.is_empty()
        && cache_name.qself.is_none()
        && cache_name.path.is_ident("cache")
}

fn expression_path_matches(expression: &syn::Expr, expected: &syn::Path) -> bool {
    let syn::Expr::Path(path) = expression else {
        return false;
    };
    path.attrs.is_empty()
        && path.qself.is_none()
        && operations::source_syntax::tokens(&path.path)
            == operations::source_syntax::tokens(expected)
}

fn check_dispatch_roots(
    recipe: &Recipe,
    roots: (usize, usize),
    marker: &str,
) -> Result<(), DispatchRefusal> {
    for (root, name) in [(roots.0, "new_search_cache"), (roots.1, "is_valid")] {
        let function = recipe.functions.get(&root).ok_or(DispatchRefusal::Root)?;
        if function.identity != format!("{marker}::{name}")
            || recipe
                .roots
                .iter()
                .filter(|candidate| **candidate == root)
                .count()
                != 1
        {
            return Err(DispatchRefusal::Root);
        }
    }
    Ok(())
}

// Reuse the original projections and refusal order without another body
// window, fabricated frame bytes or a whole-stack completeness claim.
pub(in crate::schema_validation) fn generated_stack_data(
    recipe: &Recipe,
    schedule: &OwnerSchedule,
) -> Result<GeneratedStackData, Refusal> {
    let shape = derive_shape(recipe)?;
    let partial_cleanup = partial_cleanup_paths(recipe, &shape, schedule)?;
    let unwind_cleanup = unwind_cleanup_paths(recipe, &shape, schedule)?;
    Ok(GeneratedStackData {
        shape,
        partial_cleanup,
        unwind_cleanup,
    })
}

struct OwnerAnalysis {
    owner: String,
    marker: String,
    operations: BodyOperations,
    shape: Result<StackShape, Refusal>,
    partial_cleanup: Result<Vec<PartialCleanupPath>, Refusal>,
    unwind_cleanup: Result<Vec<UnwindCleanupPath>, Refusal>,
}

fn unwind_cleanup_paths(
    recipe: &Recipe,
    shape: &StackShape,
    schedule: &OwnerSchedule,
) -> Result<Vec<UnwindCleanupPath>, Refusal> {
    let lifecycle = schedule
        .generated_field_lifecycle(recipe)
        .map_err(|_error| Refusal::UnwindSource)?;
    if *shape != derive_shape(recipe)? {
        return Err(Refusal::UnwindShape);
    }
    let factory_root = schedule.roots().0;
    let mut result = Vec::new();
    for prefix in once(lifecycle.initial_readiness()).chain(lifecycle.field_initializers()) {
        let (region, initialized) = prefix.on_unwind_in_region();
        let mut links = shape
            .calls
            .iter()
            .filter(|edge| edge.site.function == factory_root && edge.target == region.function);
        let link = links.next().ok_or(Refusal::UnwindShape)?;
        if links.next().is_some() {
            return Err(Refusal::UnwindShape);
        }
        let retained = ActivePath {
            frames: vec![
                FrameKey::Function(factory_root),
                FrameKey::Function(region.function),
            ],
            calls: vec![link.site.clone()],
            duties: Vec::new(),
        };
        if shape.paths.iter().filter(|path| **path == retained).count() != 1 {
            return Err(Refusal::UnwindShape);
        }
        // Called frames have unwound before these local field drops run.
        // A partially constructed current cache stays in its library slot.
        let cache_drops = initialized
            .duties()
            .map(|(field, program, site)| {
                let mut activation = retained.clone();
                activation.duties.push(StackDuty {
                    site: site.clone(),
                    kind: DutyKind::CacheDrop {
                        field: field.to_owned(),
                        program: program.to_owned(),
                    },
                });
                activation
            })
            .collect();
        result.push(UnwindCleanupPath {
            region: region.clone(),
            retained,
            cache_drops,
        });
    }
    Ok(result)
}

fn partial_cleanup_paths(
    recipe: &Recipe,
    shape: &StackShape,
    schedule: &OwnerSchedule,
) -> Result<Vec<PartialCleanupPath>, Refusal> {
    let factory_root = schedule.roots().0;
    let factory = recipe
        .functions
        .get(&factory_root)
        .ok_or(Refusal::PartialCleanup)?;
    if shape.roots != recipe.roots
        || recipe
            .roots
            .iter()
            .filter(|root| **root == factory_root)
            .count()
            != 1
    {
        return Err(Refusal::PartialCleanup);
    }
    let lifecycle = schedule
        .generated_field_lifecycle(recipe)
        .map_err(|_error| Refusal::PartialCleanup)?;
    let mut result = Vec::new();
    for prefix in lifecycle.field_initializers() {
        let (early_return, drops) = prefix.on_none();
        let (initializer, _) = prefix.on_unwind_in_region();
        let initialized_fields = drops
            .duties()
            .map(|(field, _, _)| field.to_owned())
            .collect::<Vec<_>>();
        let inner = recipe
            .functions
            .get(&initializer.function)
            .ok_or(Refusal::PartialCleanup)?;
        let mut calls = Vec::new();
        model::walk(&factory.body, &mut |op| {
            if matches!(&op.kind, Kind::Call { target, .. } if *target == initializer.function) {
                calls.push(op.site.clone());
            }
            Ok(())
        })
        .map_err(|_error| Refusal::PartialCleanup)?;
        let [call] = calls.as_slice() else {
            return Err(Refusal::PartialCleanup);
        };
        let mut exits = 0_usize;
        model::walk(&inner.body, &mut |op| {
            if op.site == *early_return
                && matches!(&op.kind, Kind::Exit(Exit::TryNone(target), _) if *target == inner.body.site)
            {
                exits = exits.checked_add(1).ok_or(operations::Refusal::Overflow)?;
            }
            Ok(())
        }).map_err(|_error| Refusal::PartialCleanup)?;
        if exits != 1 {
            return Err(Refusal::PartialCleanup);
        }
        let expected = ActivePath {
            frames: vec![
                FrameKey::Function(factory_root),
                FrameKey::Function(initializer.function),
            ],
            calls: vec![call.clone()],
            duties: vec![StackDuty {
                site: initializer.clone(),
                kind: DutyKind::Primitive(
                    Primitive::CacheConstruction,
                    "Regex::create_cache".to_owned(),
                ),
            }],
        };
        let mut matching = shape
            .paths
            .iter()
            .filter(|path| path.duties.iter().any(|duty| duty.site == *initializer));
        let Some(candidate) = matching.next() else {
            return Err(Refusal::PartialCleanup);
        };
        if matching.next().is_some() || *candidate != expected {
            return Err(Refusal::PartialCleanup);
        }
        // Readiness is an argument evaluated before create_cache is entered.
        // Prior fields need release, but the pending constructor cannot be live.
        let mut path = candidate.clone();
        path.duties.clear();
        let cache_drops = partial_cache_drops(schedule, initializer, &initialized_fields, &path)?;
        result.push(PartialCleanupPath {
            initializer: initializer.clone(),
            early_return: early_return.clone(),
            path,
            initialized_fields,
            cache_drops,
        });
    }
    Ok(result)
}

fn partial_cache_drops(
    schedule: &OwnerSchedule,
    initializer: &Site,
    initialized_fields: &[String],
    context: &ActivePath,
) -> Result<Vec<ActivePath>, Refusal> {
    let mut prefix = Vec::new();
    let mut drops = Vec::new();
    for (field, program, site, _) in schedule.initializers() {
        if site == initializer {
            if prefix.as_slice() != initialized_fields {
                return Err(Refusal::PartialCleanup);
            }
            return Ok(drops);
        }
        prefix.push(field.to_owned());
        let mut activation = context.clone();
        activation.duties.push(StackDuty {
            site: site.clone(),
            kind: DutyKind::CacheDrop {
                field: field.to_owned(),
                program: program.to_owned(),
            },
        });
        drops.push(activation);
    }
    Err(Refusal::PartialCleanup)
}

// The sole input is the checked body's canonical Recipe. These projections
// retain unresolved helper/unwind duties and cannot complete a source proof.
fn derive_shape(recipe: &Recipe) -> Result<StackShape, Refusal> {
    for root in &recipe.roots {
        if !recipe.functions.contains_key(root) {
            return Err(Refusal::MissingCallee(*root));
        }
    }
    let mut shape = StackShape {
        roots: recipe.roots.clone(),
        frames: recipe
            .functions
            .keys()
            .map(|id| FrameSlot {
                key: FrameKey::Function(*id),
                bytes: None,
            })
            .collect(),
        calls: Vec::new(),
        paths: Vec::new(),
        duties: Vec::new(),
    };
    let graph = inventory(recipe, &mut shape)?;
    check_cycles(recipe, &graph)?;
    shape.paths = activation_paths(recipe)?;
    Ok(shape)
}

fn children(op: &Op) -> Vec<&Op> {
    match &op.kind {
        Kind::Scope { steps, .. }
        | Kind::Evaluate(_, steps)
        | Kind::ScalarTest(_, steps)
        | Kind::ShortCircuit(_, steps) => steps.iter().collect(),
        Kind::Bind { value, .. } | Kind::Exit(_, Some(value)) => vec![value.as_ref()],
        Kind::Choice { selector, arms } => {
            let mut nodes = vec![selector.as_ref()];
            for arm in arms {
                nodes.extend(arm.guard.iter());
                nodes.push(&arm.body);
            }
            nodes
        }
        Kind::Call { evaluation, .. } => evaluation.iter().collect(),
        Kind::Primitive {
            arguments,
            source_calls,
            ..
        } => arguments.iter().chain(source_calls).collect(),
        Kind::Iterate {
            evaluation, body, ..
        }
        | Kind::Callback {
            evaluation, body, ..
        } => vec![evaluation.as_ref(), body.as_ref()],
        Kind::Construct { fields, .. } => fields.iter().map(|(_, value)| value).collect(),
        Kind::Value(_) | Kind::Service(_) | Kind::Exit(_, None) => Vec::new(),
    }
}

fn duty(op: &Op, kind: DutyKind) -> StackDuty {
    StackDuty {
        site: op.site.clone(),
        kind,
    }
}

fn local_duties(op: &Op) -> Vec<StackDuty> {
    let kinds = match &op.kind {
        Kind::Primitive { lemma, callee, .. } => vec![DutyKind::Primitive(*lemma, callee.clone())],
        Kind::Service(binding) => vec![DutyKind::Service(binding.clone())],
        Kind::Iterate {
            protocol,
            callee,
            parameters,
            ..
        }
        | Kind::Callback {
            protocol,
            callee,
            parameters,
            ..
        } => {
            let mut result = vec![DutyKind::Primitive(*protocol, callee.clone())];
            if parameters.iter().any(model::needs_cleanup) {
                result.push(DutyKind::Cleanup);
            }
            result
        }
        Kind::Scope { locals, .. } if locals.iter().any(model::needs_cleanup) => {
            vec![DutyKind::Cleanup]
        }
        Kind::Construct {
            cleanup: Some(_), ..
        } => vec![DutyKind::Cleanup],
        Kind::Value(_)
        | Kind::Scope { .. }
        | Kind::Bind { .. }
        | Kind::Evaluate(_, _)
        | Kind::ScalarTest(_, _)
        | Kind::Choice { .. }
        | Kind::ShortCircuit(_, _)
        | Kind::Call { .. }
        | Kind::Construct { cleanup: None, .. }
        | Kind::Exit(_, _) => Vec::new(),
    };
    kinds.into_iter().map(|kind| duty(op, kind)).collect()
}

fn inventory(
    recipe: &Recipe,
    shape: &mut StackShape,
) -> Result<BTreeMap<usize, Vec<usize>>, Refusal> {
    let mut graph = BTreeMap::new();
    for (id, function) in &recipe.functions {
        let mut targets = Vec::new();
        let mut pending = vec![&function.body];
        while let Some(op) = pending.pop() {
            if let Kind::Call { target, .. } = &op.kind {
                if !recipe.functions.contains_key(target) {
                    return Err(Refusal::MissingCallee(*target));
                }
                targets.push(*target);
                shape.calls.push(CallEdge {
                    site: op.site.clone(),
                    target: *target,
                });
            }
            if matches!(&op.kind, Kind::Callback { .. })
                || matches!(&op.kind, Kind::Iterate { callee, .. } if callee == "Iterator::all")
            {
                shape.frames.push(FrameSlot {
                    key: FrameKey::Callback(op.site.clone()),
                    bytes: None,
                });
            }
            shape.duties.extend(local_duties(op));
            pending.extend(children(op).into_iter().rev());
        }
        graph.insert(*id, targets);
    }
    Ok(graph)
}

enum GraphVisit {
    Open(usize),
    Close(usize),
}

fn check_cycles(recipe: &Recipe, graph: &BTreeMap<usize, Vec<usize>>) -> Result<(), Refusal> {
    let mut active = BTreeSet::new();
    let mut finished = BTreeSet::new();
    for root in recipe.roots.iter().chain(recipe.functions.keys()) {
        let mut pending = vec![GraphVisit::Open(*root)];
        while let Some(visit) = pending.pop() {
            match visit {
                GraphVisit::Open(id) => {
                    if finished.contains(&id) {
                        continue;
                    }
                    if !active.insert(id) {
                        return Err(Refusal::Cycle(id));
                    }
                    let targets = graph.get(&id).ok_or(Refusal::MissingCallee(id))?;
                    pending.push(GraphVisit::Close(id));
                    pending.extend(targets.iter().rev().map(|target| GraphVisit::Open(*target)));
                }
                GraphVisit::Close(id) => {
                    active.remove(&id);
                    finished.insert(id);
                }
            }
        }
    }
    Ok(())
}

enum Activation<'a> {
    Function(usize, ActivePath),
    Operation(&'a Op, ActivePath),
    Observe(ActivePath),
}

fn operations_at<'a>(
    nodes: impl IntoIterator<Item = &'a Op>,
    path: &ActivePath,
) -> Vec<Activation<'a>> {
    nodes
        .into_iter()
        .map(|op| Activation::Operation(op, path.clone()))
        .collect()
}

fn retaining(path: &ActivePath, boundary: StackDuty) -> ActivePath {
    let mut extended = path.clone();
    extended.duties.push(boundary);
    extended
}

fn protocol_activations<'a>(op: &'a Op, path: &ActivePath) -> Option<Vec<Activation<'a>>> {
    let (Kind::Iterate {
        protocol,
        callee,
        parameters,
        body,
        evaluation,
        ..
    }
    | Kind::Callback {
        protocol,
        callee,
        parameters,
        body,
        evaluation,
        ..
    }) = &op.kind
    else {
        return None;
    };
    let boundary = duty(op, DutyKind::Primitive(*protocol, callee.clone()));
    let inside = retaining(path, boundary);
    let mut scheduled = vec![
        Activation::Operation(evaluation, path.clone()),
        Activation::Observe(inside.clone()),
    ];
    let mut callback_path = path.clone();
    if matches!(&op.kind, Kind::Callback { .. }) || callee == "Iterator::all" {
        callback_path = inside;
        callback_path
            .frames
            .push(FrameKey::Callback(op.site.clone()));
        callback_path.calls.push(op.site.clone());
        scheduled.push(Activation::Observe(callback_path.clone()));
    }
    // A for/next call has returned before its inline body. Callback protocols
    // instead remain outstanding while the callback and its cleanup execute.
    scheduled.push(Activation::Operation(body, callback_path.clone()));
    if parameters.iter().any(model::needs_cleanup) {
        scheduled.push(Activation::Observe(retaining(
            &callback_path,
            duty(op, DutyKind::Cleanup),
        )));
    }
    Some(scheduled)
}

fn schedule<'a>(op: &'a Op, path: &ActivePath) -> Vec<Activation<'a>> {
    if let Some(protocol) = protocol_activations(op, path) {
        return protocol;
    }
    if let Kind::Call {
        target, evaluation, ..
    } = &op.kind
    {
        let mut scheduled = operations_at(evaluation, path);
        let mut callee_path = path.clone();
        callee_path.frames.push(FrameKey::Function(*target));
        callee_path.calls.push(op.site.clone());
        scheduled.push(Activation::Function(*target, callee_path));
        return scheduled;
    }
    if let Kind::Primitive {
        lemma,
        callee,
        arguments,
        source_calls,
        ..
    } = &op.kind
    {
        let mut scheduled = operations_at(arguments, path);
        let inside = retaining(path, duty(op, DutyKind::Primitive(*lemma, callee.clone())));
        scheduled.push(Activation::Observe(inside.clone()));
        scheduled.extend(operations_at(source_calls, &inside));
        return scheduled;
    }
    let mut scheduled = operations_at(children(op), path);
    scheduled.extend(
        local_duties(op)
            .into_iter()
            .map(|boundary| Activation::Observe(retaining(path, boundary))),
    );
    scheduled
}

fn activation_paths(recipe: &Recipe) -> Result<Vec<ActivePath>, Refusal> {
    let mut pending: Vec<_> = recipe
        .roots
        .iter()
        .rev()
        .map(|id| {
            Activation::Function(
                *id,
                ActivePath {
                    frames: vec![FrameKey::Function(*id)],
                    calls: Vec::new(),
                    duties: Vec::new(),
                },
            )
        })
        .collect();
    let mut paths = Vec::new();
    while let Some(activation) = pending.pop() {
        match activation {
            Activation::Function(id, path) => {
                let function = recipe
                    .functions
                    .get(&id)
                    .ok_or(Refusal::MissingCallee(id))?;
                paths.push(path.clone());
                pending.push(Activation::Operation(&function.body, path));
            }
            Activation::Operation(op, path) => {
                pending.extend(schedule(op, &path).into_iter().rev());
            }
            Activation::Observe(path) => paths.push(path),
        }
    }
    Ok(paths)
}

fn check_sources<'a>(
    seed: &'a CapturedSeed,
    view: ValidationView<'a>,
) -> Result<CheckedBodies<'a, OwnerAnalysis>, handoff::Refusal> {
    handoff::checked_bodies(seed, view, |body| {
        let operations = operations::classify_source_body(body.syntax, &[], &[])
            .map_err(|_error| handoff::Refusal::BodiesUnavailable)?;
        let shape = derive_shape(operations.recipe());
        let schedule_result =
            owner_schedule_data(operations.recipe(), view.graph(), body.owner, body.marker);
        let partial_cleanup = shape
            .as_ref()
            .map_err(|_error| Refusal::PartialCleanup)
            .and_then(|derived_shape| {
                let schedule = schedule_result
                    .as_ref()
                    .map_err(|_error| Refusal::PartialCleanup)?;
                partial_cleanup_paths(operations.recipe(), derived_shape, schedule)
            });
        let unwind_cleanup = shape
            .as_ref()
            .map_err(|_error| Refusal::UnwindShape)
            .and_then(|derived_shape| {
                let schedule = schedule_result
                    .as_ref()
                    .map_err(|_error| Refusal::UnwindSource)?;
                unwind_cleanup_paths(operations.recipe(), derived_shape, schedule)
            });
        Ok(OwnerAnalysis {
            owner: body.owner.to_owned(),
            marker: body.marker.to_owned(),
            operations,
            shape,
            partial_cleanup,
            unwind_cleanup,
        })
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum InputFunction {
    Measure,
    Visit,
    EnterContainer,
    ChargeNode,
    ChargeBytes,
    CheckStringLen,
    ChargeString,
    SerializedBytes,
    CounterWrite,
    CounterFlush,
}

// The original expression plus its lexical occurrence disambiguates equal
// expressions in different match arms; ownership is never a method name alone.
#[derive(Clone, Debug, Eq, PartialEq)]
struct InputSite {
    function: InputFunction,
    expression: String,
    occurrence: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct InputDependency {
    site: InputSite,
    operation: &'static str,
    bytes: Option<FrameBytes>,
}

// Each operation is a separate required whole-operation slot, not private
// iterator frames. Construction/next return before the serial loop body;
// retirement follows the body's return/error/unwind, never its live callee.
#[derive(Clone, Debug, Eq, PartialEq)]
struct InputIteration {
    site: InputSite,
    construction: InputDependency,
    next: InputDependency,
    retirement: InputDependency,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum InputExit {
    PropagateError,
    TailReturn,
    Return,
    Unwind,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct InputCall {
    site: InputSite,
    target: InputFunction,
    // These finish before the target frame is live, not under that frame.
    arguments: Vec<InputDependency>,
    exit: InputExit,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum InputChild {
    ArrayElement,
    ObjectValueNotKey,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct InputDescent {
    call: InputSite,
    container_entry: InputSite,
    child: InputChild,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum InputVisitBound {
    // Root visit plus at most D entered containers. A rejected container
    // still has a visit frame, including D=0; keys add no visit/depth level.
    ContainerLimitPlusRoot,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct InputRecurrence {
    entry: InputSite,
    descents: Vec<InputDescent>,
    increment: InputSite,
    rejection: InputSite,
    // Recurse only after enter_container returns this checked depth.
    returned_depth: InputSite,
    bound: InputVisitBound,
    depth_zero_scalar: Vec<InputFunction>,
    depth_zero_rejected_container: Vec<InputFunction>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum InputFrame {
    Own(InputFunction),
    WholeOperation(InputSite),
    OwnCallback(InputSite),
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct InputOwnCallback {
    site: InputSite,
    bytes: Option<FrameBytes>,
    // Our closure body is source-owned, never swallowed by the adapter slot.
    body: InputSite,
    adapter: InputDependency,
    // Extend the original caller path at Own(owner). CounterWrite inherits
    // its live serialization slot; map_err runs after serialization returns.
    active_suffix: Vec<InputFrame>,
    // These calls/retirements occur under both adapter and own callback frames.
    nested_slots: Vec<InputDependency>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CounterCallback {
    Write,
    // Available implementation, not a claim that to_writer calls flush.
    FlushProtocolOnly,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct InputSerialization {
    slot: InputDependency,
    callers: Vec<Vec<InputFunction>>,
    // Append to each caller path: one whole-operation slot, then our own
    // callback frame. No private serde/std frames or nested writer slots.
    callbacks: Vec<(CounterCallback, Vec<InputFrame>)>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum InputRelease {
    BorrowedArrayIterator,
    BorrowedObjectIterator,
    CounterLocal,
    MappedSerializationError,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct InputCleanup {
    site: InputSite,
    retained: Vec<InputFrame>,
    release: InputRelease,
    exits: Vec<InputExit>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct InputStackContract {
    // Only the schema-input walk, never whole-request preflight as a P root.
    root: InputFunction,
    frames: Vec<(InputFunction, Option<FrameBytes>)>,
    calls: Vec<InputCall>,
    recurrence: InputRecurrence,
    serialization: InputSerialization,
    own_callbacks: Vec<InputOwnCallback>,
    dependencies: Vec<InputDependency>,
    iterations: Vec<InputIteration>,
    cleanup: Vec<InputCleanup>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum InputStackRefusal {
    MissingFunction(InputFunction),
    DuplicateFunction(InputFunction),
    SourceDrift(InputFunction),
    UnsupportedOwnCall(InputSite),
}

// Retain the whole conditional projection, including its original refusal.
// This is source DATA, not common completeness or a target-frame receipt.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct InputStackData {
    result: Result<InputStackContract, InputStackRefusal>,
}

// Input-only symbolic DATA: maximum of path sums, not source authority or bytes.
#[cfg(test)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct InputSymbolicFormula {
    paths: Vec<InputSymbolicPath>,
}

#[cfg(test)]
impl InputSymbolicFormula {
    pub(in crate::schema_validation) fn root_function(&self) -> Option<&'static str> {
        let first = self.paths.first()?.terms.first()?;
        let InputStackSymbol::OwnFunction(root) = &first.symbol else {
            return None;
        };
        (first.coefficient
            == InputDepthCoefficient {
                constant: 1,
                containers: 0,
            }
            && self
                .paths
                .iter()
                .all(|path| path.terms.first() == Some(first)))
        .then_some(*root)
    }
}

#[cfg(test)]
#[derive(Clone, Debug, Eq, PartialEq)]
struct InputSymbolicPath {
    terms: Vec<InputSymbolicTerm>,
}

#[cfg(test)]
#[derive(Clone, Debug, Eq, PartialEq)]
struct InputSymbolicTerm {
    symbol: InputStackSymbol,
    coefficient: InputDepthCoefficient,
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct InputDepthCoefficient {
    constant: u64,
    // The symbolic coefficient is constant + containers * D.
    containers: u64,
}

#[cfg(test)]
#[derive(Clone, Debug, Eq, PartialEq)]
enum InputStackSymbol {
    OwnFunction(&'static str),
    OwnCallback {
        function: &'static str,
        expression: String,
        occurrence: usize,
    },
    WholeOperation {
        slot: InputDependencyStackSlot,
        target: InputTargetValue,
    },
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum InputTargetValue {
    Unknown,
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum InputSymbolicRefusal {
    SourceContract,
    NotDerived,
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(in crate::schema_validation) struct InputDependencyStackSlot {
    pub function: &'static str,
    pub expression: String,
    pub occurrence: usize,
    pub phase: &'static str,
    pub operation: &'static str,
}

fn push_input_dependency_stack_slot(
    slots: &mut Vec<InputDependencyStackSlot>,
    identities: &mut BTreeSet<(&'static str, String, usize, &'static str)>,
    site: &InputSite,
    phase: &'static str,
    operation: &'static str,
    bytes: Option<FrameBytes>,
) -> bool {
    if bytes.is_some() {
        return false;
    }
    let function = input_derivation::function_name(site.function);
    let identity = (function, site.expression.clone(), site.occurrence, phase);
    if !identities.insert(identity.clone()) {
        return false;
    }
    slots.push(InputDependencyStackSlot {
        function: identity.0,
        expression: identity.1,
        occurrence: identity.2,
        phase: identity.3,
        operation,
    });
    true
}

// Source-derived coordinator path data, not target frame bytes or a complete
// stack certificate. The report joins its callback boundary to generated roots.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CoordinatorStackData {
    pub frames: Vec<&'static str>,
    pub target_frames_unavailable: bool,
    pub active_paths: Vec<CoordinatorActivePath>,
    pub returned_before_enter: Vec<(&'static str, &'static str)>,
    pub early_returns: Vec<CoordinatorEarlyReturn>,
    #[cfg(test)]
    pub callback_stack: CoordinatorCallbackStackData,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CoordinatorActivePath {
    pub site: &'static str,
    pub frames: Vec<&'static str>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CoordinatorEarlyReturn {
    pub reason: &'static str,
    pub last_returned: &'static str,
    pub not_entered: Vec<&'static str>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum CoordinatorStackRefusal {
    SourceProfile,
}

#[cfg(test)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CoordinatorCallbackStackData {
    result: Result<native_budget::CallbackStackContract, native_budget::CallbackStackRefusal>,
}

#[cfg(test)]
impl CoordinatorCallbackStackData {
    pub(in crate::schema_validation) fn source_projection(
        &self,
    ) -> Result<&native_budget::CallbackStackContract, native_budget::CallbackStackRefusal> {
        self.result.as_ref().map_err(|error| *error)
    }
}

#[cfg(test)]
impl CoordinatorStackData {
    pub(in crate::schema_validation) fn callback_stack_data(
        &self,
    ) -> &CoordinatorCallbackStackData {
        &self.callback_stack
    }
}

impl InputStackData {
    #[cfg(test)]
    pub(in crate::schema_validation) fn symbolic_formula(
        &self,
    ) -> Result<InputSymbolicFormula, InputSymbolicRefusal> {
        let contract = self
            .result
            .as_ref()
            .map_err(|_error| InputSymbolicRefusal::SourceContract)?;
        if self.target_frames_unavailable() != Some(true) {
            return Err(InputSymbolicRefusal::NotDerived);
        }
        let slots = self
            .source_dependency_stack_slots()
            .ok_or(InputSymbolicRefusal::NotDerived)?;
        input_symbolic::derive(contract, &slots)
    }

    pub(in crate::schema_validation) fn own_frame_count(&self) -> Option<usize> {
        self.result
            .as_ref()
            .ok()
            .map(|contract| contract.frames.len())
    }

    #[cfg(test)]
    pub(in crate::schema_validation) fn function_frames(&self) -> Option<Vec<&'static str>> {
        self.result
            .as_ref()
            .ok()
            .map(input_derivation::function_frames)
    }

    pub(in crate::schema_validation) fn cleanup_path_count(&self) -> Option<usize> {
        self.result
            .as_ref()
            .ok()
            .map(|contract| contract.cleanup.len())
    }

    pub(in crate::schema_validation) fn target_frames_unavailable(&self) -> Option<bool> {
        self.result.as_ref().ok().map(|contract| {
            contract.frames.iter().all(|(_, bytes)| bytes.is_none())
                && once(&contract.serialization.slot)
                    .chain(&contract.dependencies)
                    .chain(contract.calls.iter().flat_map(|call| &call.arguments))
                    .chain(contract.iterations.iter().flat_map(|iteration| {
                        [
                            &iteration.construction,
                            &iteration.next,
                            &iteration.retirement,
                        ]
                    }))
                    .chain(
                        contract.own_callbacks.iter().flat_map(|callback| {
                            once(&callback.adapter).chain(&callback.nested_slots)
                        }),
                    )
                    .all(|slot| slot.bytes.is_none())
                && contract
                    .own_callbacks
                    .iter()
                    .all(|callback| callback.bytes.is_none())
        })
    }

    pub(in crate::schema_validation) fn source_dependency_stack_slots(
        &self,
    ) -> Option<Vec<InputDependencyStackSlot>> {
        let contract = self.result.as_ref().ok()?;
        let mut slots = Vec::new();
        let mut identities = BTreeSet::new();
        let mut push = |site: &InputSite,
                        phase: &'static str,
                        operation: &'static str,
                        bytes: Option<FrameBytes>| {
            push_input_dependency_stack_slot(
                &mut slots,
                &mut identities,
                site,
                phase,
                operation,
                bytes,
            )
        };

        if !push(
            &contract.serialization.slot.site,
            "serialization",
            contract.serialization.slot.operation,
            contract.serialization.slot.bytes,
        ) {
            return None;
        }
        for dependency in &contract.dependencies {
            if !push(
                &dependency.site,
                "direct_dependency",
                dependency.operation,
                dependency.bytes,
            ) {
                return None;
            }
        }
        for call in &contract.calls {
            for argument in &call.arguments {
                if !push(
                    &argument.site,
                    "call_argument",
                    argument.operation,
                    argument.bytes,
                ) {
                    return None;
                }
            }
        }
        for iteration in &contract.iterations {
            for (phase, dependency) in [
                ("iterator_construction", &iteration.construction),
                ("iterator_next", &iteration.next),
                ("iterator_retirement", &iteration.retirement),
            ] {
                if !push(
                    &dependency.site,
                    phase,
                    dependency.operation,
                    dependency.bytes,
                ) {
                    return None;
                }
            }
        }
        for callback in &contract.own_callbacks {
            if !push(
                &callback.adapter.site,
                "callback_adapter",
                callback.adapter.operation,
                callback.adapter.bytes,
            ) {
                return None;
            }
            for nested in &callback.nested_slots {
                if !push(
                    &nested.site,
                    "callback_nested",
                    nested.operation,
                    nested.bytes,
                ) {
                    return None;
                }
            }
        }
        for cleanup in &contract.cleanup {
            let operation = match cleanup.release {
                InputRelease::BorrowedArrayIterator => "borrowed array iterator cleanup",
                InputRelease::BorrowedObjectIterator => "borrowed object iterator cleanup",
                InputRelease::CounterLocal => "Counter local cleanup",
                InputRelease::MappedSerializationError => "mapped serialization error cleanup",
            };
            if !push(&cleanup.site, "cleanup", operation, None) {
                return None;
            }
        }
        slots.sort();
        Some(slots)
    }
}

pub(in crate::schema_validation) fn input_stack_data(
    definitions: &[(SourceRole, syn::Item)],
) -> InputStackData {
    InputStackData {
        result: derive_input_stack(definitions),
    }
}

#[cfg(test)]
pub(in crate::schema_validation) fn coordinator_stack_data(
    definitions: &[(SourceRole, syn::Item)],
) -> Result<CoordinatorStackData, CoordinatorStackRefusal> {
    native_budget::source_data(definitions)
}

#[cfg(test)]
use input_derivation::derive_input_stack;

#[cfg(test)]
mod input_symbolic {
    use super::{
        InputDependencyStackSlot, InputDepthCoefficient, InputFrame, InputFunction, InputSite,
        InputStackContract, InputStackSymbol, InputSymbolicFormula, InputSymbolicPath,
        InputSymbolicRefusal as Refusal, InputSymbolicTerm, InputTargetValue, InputVisitBound,
        input_derivation,
    };

    struct Projection<'a> {
        contract: &'a InputStackContract,
        slots: &'a [InputDependencyStackSlot],
        visit: InputFunction,
    }

    pub(super) fn derive(
        contract: &InputStackContract,
        slots: &[InputDependencyStackSlot],
    ) -> Result<InputSymbolicFormula, Refusal> {
        let mut entries = contract
            .calls
            .iter()
            .filter(|call| call.site == contract.recurrence.entry);
        let entry = entries.next().ok_or(Refusal::NotDerived)?;
        if entries.next().is_some() || entry.site.function != contract.root {
            return Err(Refusal::NotDerived);
        }
        let projection = Projection {
            contract,
            slots,
            visit: entry.target,
        };
        let paths = projection.function_paths()?;
        projection.check_recurrence(&paths)?;
        projection.check_serialization(&paths)?;
        let mut formula = InputSymbolicFormula { paths: Vec::new() };
        for path in &paths {
            projection.observe(&mut formula, path)?;
            projection.function_requirements(&mut formula, path)?;
        }
        projection.callbacks(&mut formula, &paths)?;
        projection.cleanup(&mut formula, &paths)?;
        if slots.iter().any(|slot| {
            !formula.paths.iter().any(|path| {
                path.terms.iter().any(|term| {
                    matches!(&term.symbol,
                InputStackSymbol::WholeOperation { slot: used, .. } if used == slot)
                })
            })
        }) {
            return Err(Refusal::NotDerived);
        }
        Ok(formula)
    }

    impl Projection<'_> {
        fn function_paths(&self) -> Result<Vec<Vec<InputFrame>>, Refusal> {
            let mut pending = vec![vec![InputFrame::Own(self.contract.root)]];
            let mut paths = Vec::new();
            while let Some(path) = pending.pop() {
                if paths.contains(&path) {
                    continue;
                }
                let Some(InputFrame::Own(owner)) = path.last() else {
                    return Err(Refusal::NotDerived);
                };
                paths.push(path.clone());
                for call in self
                    .contract
                    .calls
                    .iter()
                    .filter(|call| call.site.function == *owner)
                {
                    if path.contains(&InputFrame::Own(call.target)) {
                        if call.target != self.visit
                            || *owner != self.visit
                            || !self
                                .contract
                                .recurrence
                                .descents
                                .iter()
                                .any(|descent| descent.call == call.site)
                        {
                            return Err(Refusal::NotDerived);
                        }
                        continue;
                    }
                    let mut callee = path.clone();
                    callee.push(InputFrame::Own(call.target));
                    pending.push(callee);
                }
                if *owner == self.contract.serialization.slot.site.function {
                    // Flush remains a protocol alternative, not a claimed to_writer call.
                    for (_, suffix) in &self.contract.serialization.callbacks {
                        if suffix.is_empty()
                            || suffix.iter().any(|frame| {
                                matches!(frame, InputFrame::Own(_)) && path.contains(frame)
                            })
                        {
                            return Err(Refusal::NotDerived);
                        }
                        let mut callback = path.clone();
                        callback.extend(suffix.iter().cloned());
                        pending.push(callback);
                    }
                }
            }
            Ok(paths)
        }

        fn check_recurrence(&self, paths: &[Vec<InputFrame>]) -> Result<(), Refusal> {
            let recurrence = &self.contract.recurrence;
            match recurrence.bound {
                InputVisitBound::ContainerLimitPlusRoot => {}
            }
            if recurrence.descents.is_empty() {
                return Err(Refusal::NotDerived);
            }
            for descent in &recurrence.descents {
                let recursive = self.contract.calls.iter().any(|call| {
                    call.site == descent.call
                        && call.site.function == self.visit
                        && call.target == self.visit
                });
                let container = self
                    .contract
                    .calls
                    .iter()
                    .find(|call| {
                        call.site == descent.container_entry && call.site.function == self.visit
                    })
                    .ok_or(Refusal::NotDerived)?;
                if !recursive
                    || recurrence.increment.function != container.target
                    || recurrence.rejection.function != container.target
                    || recurrence.returned_depth.function != container.target
                {
                    return Err(Refusal::NotDerived);
                }
            }
            for source_path in [
                &recurrence.depth_zero_scalar,
                &recurrence.depth_zero_rejected_container,
            ] {
                let frames = source_path
                    .iter()
                    .copied()
                    .map(InputFrame::Own)
                    .collect::<Vec<_>>();
                if !paths.contains(&frames)
                    || source_path
                        .iter()
                        .filter(|function| **function == self.visit)
                        .count()
                        != 1
                {
                    return Err(Refusal::NotDerived);
                }
            }
            Ok(())
        }

        fn check_serialization(&self, paths: &[Vec<InputFrame>]) -> Result<(), Refusal> {
            let serialization = &self.contract.serialization;
            let callers = serialization
                .callers
                .iter()
                .map(|caller| {
                    caller
                        .iter()
                        .copied()
                        .map(InputFrame::Own)
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>();
            let owner = InputFrame::Own(serialization.slot.site.function);
            if callers.is_empty()
                || callers.iter().any(|caller| !paths.contains(caller))
                || paths
                    .iter()
                    .filter(|path| path.last() == Some(&owner))
                    .any(|path| !callers.contains(path))
            {
                return Err(Refusal::NotDerived);
            }
            for (_, suffix) in &serialization.callbacks {
                if suffix.first()
                    != Some(&InputFrame::WholeOperation(serialization.slot.site.clone()))
                    || !matches!(suffix.last(), Some(InputFrame::Own(_)))
                {
                    return Err(Refusal::NotDerived);
                }
            }
            Ok(())
        }

        fn required_term(
            &self,
            site: &InputSite,
            phase: &str,
        ) -> Result<InputSymbolicTerm, Refusal> {
            let mut matching = self.slots.iter().filter(|slot| {
                slot.function == input_derivation::function_name(site.function)
                    && slot.expression == site.expression
                    && slot.occurrence == site.occurrence
                    && slot.phase == phase
            });
            let slot = matching.next().ok_or(Refusal::NotDerived)?;
            if matching.next().is_some() {
                return Err(Refusal::NotDerived);
            }
            Ok(InputSymbolicTerm {
                symbol: InputStackSymbol::WholeOperation {
                    slot: slot.clone(),
                    target: InputTargetValue::Unknown,
                },
                coefficient: InputDepthCoefficient {
                    constant: 1,
                    containers: 0,
                },
            })
        }

        fn frame_term(&self, frame: &InputFrame) -> Result<InputSymbolicTerm, Refusal> {
            let symbol = match frame {
                InputFrame::Own(function) => {
                    if self
                        .contract
                        .frames
                        .iter()
                        .filter(|(owner, bytes)| owner == function && bytes.is_none())
                        .count()
                        != 1
                    {
                        return Err(Refusal::NotDerived);
                    }
                    InputStackSymbol::OwnFunction(input_derivation::function_name(*function))
                }
                InputFrame::OwnCallback(site) => {
                    if !self
                        .contract
                        .own_callbacks
                        .iter()
                        .any(|callback| callback.site == *site)
                    {
                        return Err(Refusal::NotDerived);
                    }
                    InputStackSymbol::OwnCallback {
                        function: input_derivation::function_name(site.function),
                        expression: site.expression.clone(),
                        occurrence: site.occurrence,
                    }
                }
                InputFrame::WholeOperation(site) => {
                    let phase = if *site == self.contract.serialization.slot.site {
                        "serialization"
                    } else {
                        "callback_adapter"
                    };
                    return self.required_term(site, phase);
                }
            };
            Ok(InputSymbolicTerm {
                symbol,
                coefficient: InputDepthCoefficient {
                    constant: 1,
                    containers: u64::from(*frame == InputFrame::Own(self.visit)),
                },
            })
        }

        fn terms(&self, frames: &[InputFrame]) -> Result<Vec<InputSymbolicTerm>, Refusal> {
            frames.iter().map(|frame| self.frame_term(frame)).collect()
        }

        fn observe(
            &self,
            formula: &mut InputSymbolicFormula,
            frames: &[InputFrame],
        ) -> Result<(), Refusal> {
            let path = InputSymbolicPath {
                terms: self.terms(frames)?,
            };
            if !formula.paths.contains(&path) {
                formula.paths.push(path);
            }
            Ok(())
        }

        fn observe_requirement(
            &self,
            formula: &mut InputSymbolicFormula,
            frames: &[InputFrame],
            site: &InputSite,
            phase: &str,
        ) -> Result<(), Refusal> {
            let mut terms = self.terms(frames)?;
            terms.push(self.required_term(site, phase)?);
            let path = InputSymbolicPath { terms };
            if !formula.paths.contains(&path) {
                formula.paths.push(path);
            }
            Ok(())
        }

        fn function_requirements(
            &self,
            formula: &mut InputSymbolicFormula,
            path: &[InputFrame],
        ) -> Result<(), Refusal> {
            let Some(InputFrame::Own(owner)) = path.last() else {
                return Err(Refusal::NotDerived);
            };
            for call in self
                .contract
                .calls
                .iter()
                .filter(|call| call.site.function == *owner)
            {
                // Arguments stay on the caller path, never on the callee path.
                for argument in &call.arguments {
                    self.observe_requirement(formula, path, &argument.site, "call_argument")?;
                }
            }
            for dependency in self
                .contract
                .dependencies
                .iter()
                .filter(|dependency| dependency.site.function == *owner)
            {
                self.observe_requirement(formula, path, &dependency.site, "direct_dependency")?;
            }
            for iteration in self
                .contract
                .iterations
                .iter()
                .filter(|iteration| iteration.site.function == *owner)
            {
                for (phase, dependency) in [
                    ("iterator_construction", &iteration.construction),
                    ("iterator_next", &iteration.next),
                    ("iterator_retirement", &iteration.retirement),
                ] {
                    self.observe_requirement(formula, path, &dependency.site, phase)?;
                }
            }
            if self.contract.serialization.slot.site.function == *owner {
                self.observe_requirement(
                    formula,
                    path,
                    &self.contract.serialization.slot.site,
                    "serialization",
                )?;
            }
            Ok(())
        }

        fn callbacks(
            &self,
            formula: &mut InputSymbolicFormula,
            paths: &[Vec<InputFrame>],
        ) -> Result<(), Refusal> {
            for callback in &self.contract.own_callbacks {
                let owner = InputFrame::Own(callback.site.function);
                if callback.active_suffix.first() != Some(&owner)
                    || callback.active_suffix.last()
                        != Some(&InputFrame::OwnCallback(callback.site.clone()))
                    || callback.body.function != callback.site.function
                {
                    return Err(Refusal::NotDerived);
                }
                for caller in paths.iter().filter(|path| path.last() == Some(&owner)) {
                    self.observe_requirement(
                        formula,
                        caller,
                        &callback.adapter.site,
                        "callback_adapter",
                    )?;
                    let mut active = caller.clone();
                    active.extend(callback.active_suffix.iter().skip(1).cloned());
                    self.observe(formula, &active)?;
                    for nested in &callback.nested_slots {
                        self.observe_requirement(
                            formula,
                            &active,
                            &nested.site,
                            "callback_nested",
                        )?;
                    }
                }
            }
            Ok(())
        }

        fn cleanup(
            &self,
            formula: &mut InputSymbolicFormula,
            paths: &[Vec<InputFrame>],
        ) -> Result<(), Refusal> {
            for cleanup in &self.contract.cleanup {
                let Some(InputFrame::Own(owner)) = cleanup.retained.first() else {
                    return Err(Refusal::NotDerived);
                };
                if cleanup.exits.is_empty() {
                    return Err(Refusal::NotDerived);
                }
                for caller in paths
                    .iter()
                    .filter(|path| path.last() == Some(&InputFrame::Own(*owner)))
                {
                    let mut retained = caller.clone();
                    retained.extend(cleanup.retained.iter().skip(1).cloned());
                    // Each exit/drop is serial after its callee returns or unwinds.
                    for _exit in &cleanup.exits {
                        self.observe_requirement(formula, &retained, &cleanup.site, "cleanup")?;
                    }
                }
            }
            Ok(())
        }
    }
}

// This is a projection of the two existing exact profiles, not a Rust body
// classifier. No unsupported syntax acquires a meaning or a dependency price.
// Profile selection does not prove absence of extra own Drop impls or close
// transitive field types. Those remain obligations before whole-stack cleanup
// can be complete; the source window's byte identity is not that semantic proof.
#[cfg(test)]
mod input_derivation {
    use super::{
        CounterCallback, InputCall, InputChild, InputCleanup, InputDependency, InputDescent,
        InputExit, InputFrame, InputFunction, InputIteration, InputOwnCallback, InputRecurrence,
        InputRelease, InputSerialization, InputSite, InputStackContract, InputStackRefusal,
        InputVisitBound, SourceRole,
    };
    use crate::schema_validation::{
        operations::source_syntax::{original_calls, tokens},
        work::{StackSelectionRefusal, stack_function, stack_profile_matches},
    };
    use std::{iter, ptr};
    use syn::{Block, Expr, Stmt};

    const FUNCTIONS: &[InputFunction] = &[
        InputFunction::Measure,
        InputFunction::Visit,
        InputFunction::EnterContainer,
        InputFunction::ChargeNode,
        InputFunction::ChargeBytes,
        InputFunction::CheckStringLen,
        InputFunction::ChargeString,
        InputFunction::SerializedBytes,
        InputFunction::CounterWrite,
        InputFunction::CounterFlush,
    ];

    fn identity(function: InputFunction) -> (SourceRole, Option<&'static str>, &'static str) {
        match function {
            InputFunction::Measure => (SourceRole::Input, None, "measure_schema_input"),
            InputFunction::Visit => (SourceRole::Input, Some("InputMeasurement"), "visit"),
            InputFunction::EnterContainer => (
                SourceRole::Input,
                Some("InputMeasurement"),
                "enter_container",
            ),
            InputFunction::ChargeNode => {
                (SourceRole::Input, Some("InputMeasurement"), "charge_node")
            }
            InputFunction::ChargeBytes => {
                (SourceRole::Input, Some("InputMeasurement"), "charge_bytes")
            }
            InputFunction::CheckStringLen => (
                SourceRole::Input,
                Some("InputMeasurement"),
                "check_string_len",
            ),
            InputFunction::ChargeString => {
                (SourceRole::Input, Some("InputMeasurement"), "charge_string")
            }
            InputFunction::SerializedBytes => (SourceRole::JsonSize, None, "serialized_json_bytes"),
            InputFunction::CounterWrite => (SourceRole::JsonSize, Some("Counter"), "write"),
            InputFunction::CounterFlush => (SourceRole::JsonSize, Some("Counter"), "flush"),
        }
    }

    pub(super) fn function_name(function: InputFunction) -> &'static str {
        identity(function).2
    }

    pub(super) fn function_frames(contract: &InputStackContract) -> Vec<&'static str> {
        contract
            .frames
            .iter()
            .map(|(function, _bytes)| identity(*function).2)
            .collect()
    }

    struct Node<'a> {
        expression: &'a Expr,
        site: InputSite,
        exit: InputExit,
    }

    // Lexical occurrences belong to the original function, including arguments
    // and closure bodies. No expression here is constructed from oracle data.
    fn block_nodes<'a>(
        owner: InputFunction,
        block: &'a Block,
        exit: InputExit,
        nodes: &mut Vec<Node<'a>>,
    ) -> Result<(), InputStackRefusal> {
        for statement in &block.stmts {
            match statement {
                Stmt::Local(local) => {
                    if let Some(init) = &local.init {
                        expr_nodes(owner, &init.expr, InputExit::Return, nodes)?;
                    }
                }
                Stmt::Expr(expression, semicolon) => expr_nodes(
                    owner,
                    expression,
                    if semicolon.is_none() {
                        exit
                    } else {
                        InputExit::Return
                    },
                    nodes,
                )?,
                Stmt::Item(_) | Stmt::Macro(_) => {
                    return Err(InputStackRefusal::SourceDrift(owner));
                }
            }
        }
        Ok(())
    }

    fn expr_nodes<'a>(
        owner: InputFunction,
        expression: &'a Expr,
        exit: InputExit,
        nodes: &mut Vec<Node<'a>>,
    ) -> Result<(), InputStackRefusal> {
        let ordinary = InputExit::Return;
        match expression {
            Expr::Try(value) => expr_nodes(owner, &value.expr, InputExit::PropagateError, nodes)?,
            Expr::Call(call) => {
                expr_nodes(owner, &call.func, ordinary, nodes)?;
                for argument in &call.args {
                    expr_nodes(owner, argument, ordinary, nodes)?;
                }
            }
            Expr::MethodCall(call) => {
                expr_nodes(owner, &call.receiver, exit, nodes)?;
                for argument in &call.args {
                    expr_nodes(owner, argument, ordinary, nodes)?;
                }
            }
            Expr::Block(value) => block_nodes(owner, &value.block, exit, nodes)?,
            Expr::If(value) => {
                expr_nodes(owner, &value.cond, ordinary, nodes)?;
                block_nodes(owner, &value.then_branch, exit, nodes)?;
                if let Some((_, branch)) = &value.else_branch {
                    expr_nodes(owner, branch, exit, nodes)?;
                }
            }
            Expr::Match(value) => {
                expr_nodes(owner, &value.expr, ordinary, nodes)?;
                for arm in &value.arms {
                    expr_nodes(owner, &arm.body, exit, nodes)?;
                }
            }
            Expr::ForLoop(value) => {
                expr_nodes(owner, &value.expr, ordinary, nodes)?;
                block_nodes(owner, &value.body, ordinary, nodes)?;
            }
            Expr::Return(value) => {
                if let Some(returned_expression) = &value.expr {
                    expr_nodes(owner, returned_expression, ordinary, nodes)?;
                }
            }
            Expr::Closure(value) => expr_nodes(owner, &value.body, ordinary, nodes)?,
            Expr::Assign(value) => {
                expr_nodes(owner, &value.left, ordinary, nodes)?;
                expr_nodes(owner, &value.right, ordinary, nodes)?;
            }
            Expr::Binary(value) => {
                expr_nodes(owner, &value.left, ordinary, nodes)?;
                expr_nodes(owner, &value.right, ordinary, nodes)?;
            }
            Expr::Field(value) => expr_nodes(owner, &value.base, ordinary, nodes)?,
            Expr::Reference(value) => expr_nodes(owner, &value.expr, ordinary, nodes)?,
            Expr::Unary(value) => expr_nodes(owner, &value.expr, ordinary, nodes)?,
            Expr::Struct(value) => {
                for field in &value.fields {
                    expr_nodes(owner, &field.expr, ordinary, nodes)?;
                }
            }
            Expr::Tuple(value) => {
                for element in &value.elems {
                    expr_nodes(owner, element, ordinary, nodes)?;
                }
            }
            Expr::Lit(_) | Expr::Path(_) => {}
            Expr::Array(_)
            | Expr::Async(_)
            | Expr::Await(_)
            | Expr::Break(_)
            | Expr::Cast(_)
            | Expr::Const(_)
            | Expr::Continue(_)
            | Expr::Group(_)
            | Expr::Index(_)
            | Expr::Infer(_)
            | Expr::Let(_)
            | Expr::Loop(_)
            | Expr::Macro(_)
            | Expr::Paren(_)
            | Expr::Range(_)
            | Expr::RawAddr(_)
            | Expr::Repeat(_)
            | Expr::TryBlock(_)
            | Expr::Unsafe(_)
            | Expr::Verbatim(_)
            | Expr::While(_)
            | Expr::Yield(_)
            | _ => return Err(InputStackRefusal::SourceDrift(owner)),
        }
        let expression_tokens = tokens(expression);
        let occurrence = nodes
            .iter()
            .filter(|node| node.site.expression == expression_tokens)
            .count();
        nodes.push(Node {
            expression,
            site: InputSite {
                function: owner,
                expression: expression_tokens,
                occurrence,
            },
            exit,
        });
        Ok(())
    }

    fn callee(expression: &Expr) -> Option<String> {
        if let Expr::MethodCall(call) = expression {
            Some(call.method.to_string())
        } else if let Expr::Call(call) = expression {
            Some(tokens(&call.func))
        } else {
            None
        }
    }

    fn method(expression: &Expr, name: &str) -> bool {
        matches!(expression, Expr::MethodCall(call) if call.method == name)
    }

    fn dependency(node: &Node<'_>, operation: &'static str) -> InputDependency {
        InputDependency {
            site: node.site.clone(),
            operation,
            bytes: None,
        }
    }

    fn selected<'a, 'b>(
        nodes: &'a [Node<'b>],
        owner: InputFunction,
        predicate: impl Fn(&Node<'b>) -> bool,
    ) -> Result<&'a Node<'b>, InputStackRefusal> {
        let mut matching = nodes
            .iter()
            .filter(|node| node.site.function == owner && predicate(node));
        let node = matching
            .next()
            .ok_or(InputStackRefusal::SourceDrift(owner))?;
        if matching.next().is_some() {
            return Err(InputStackRefusal::SourceDrift(owner));
        }
        Ok(node)
    }

    fn original<'a, 'b>(
        nodes: &'a [Node<'b>],
        owner: InputFunction,
        expression: &Expr,
    ) -> Result<&'a Node<'b>, InputStackRefusal> {
        selected(nodes, owner, |node| {
            ptr::eq(ptr::from_ref(node.expression), ptr::from_ref(expression))
        })
    }

    pub(super) fn derive_input_stack(
        definitions: &[(SourceRole, syn::Item)],
    ) -> Result<InputStackContract, InputStackRefusal> {
        let mut functions = Vec::new();
        // Census every function before classifying any body. An impl's other
        // methods cannot mask a missing/duplicate member or change its owner.
        for function in FUNCTIONS {
            let (role, owner, name) = identity(*function);
            let source =
                stack_function(definitions, role, owner, name).map_err(|error| match error {
                    StackSelectionRefusal::Missing => InputStackRefusal::MissingFunction(*function),
                    StackSelectionRefusal::Duplicate => {
                        InputStackRefusal::DuplicateFunction(*function)
                    }
                })?;
            functions.push((*function, source));
        }
        let mut nodes = Vec::new();
        for (function, source) in &functions {
            let mut actual = Vec::new();
            block_nodes(*function, source.body(), InputExit::TailReturn, &mut actual)?;
            let mut profile = Vec::new();
            block_nodes(
                *function,
                source.profile_body(),
                InputExit::TailReturn,
                &mut profile,
            )?;
            // Callee names are diagnostic only. Exact signatures, receivers,
            // arguments, bindings and bodies must still match the owner profile.
            for node in &actual {
                if let Some(name) = callee(node.expression)
                    && !profile
                        .iter()
                        .any(|candidate| callee(candidate.expression).as_ref() == Some(&name))
                {
                    return Err(InputStackRefusal::UnsupportedOwnCall(node.site.clone()));
                }
            }
            if !source.matches_profile() {
                return Err(InputStackRefusal::SourceDrift(*function));
            }
            nodes.extend(actual);
        }
        for (role, owner) in [
            (SourceRole::Input, InputFunction::Measure),
            (SourceRole::JsonSize, InputFunction::SerializedBytes),
        ] {
            if !stack_profile_matches(definitions, role) {
                return Err(InputStackRefusal::SourceDrift(owner));
            }
        }
        let calls = project_calls(&nodes)?;
        let recurrence = project_recurrence(&nodes, &calls)?;
        let serialization = project_serialization(&nodes, &calls)?;
        let own_callbacks = project_callbacks(&nodes)?;
        let (iterations, mut cleanup) = project_iterations(&nodes, &calls)?;
        cleanup.push(InputCleanup {
            site: serialization.slot.site.clone(),
            retained: vec![InputFrame::Own(InputFunction::SerializedBytes)],
            release: InputRelease::CounterLocal,
            exits: returning_exits(),
        });
        for owner in [InputFunction::Visit, InputFunction::ChargeString] {
            for callback in own_callbacks.iter().filter(|callback| {
                callback.site.function == owner && callback.adapter.operation == "Result::map_err"
            }) {
                let mut retained = path_to(&calls, owner)?
                    .into_iter()
                    .map(InputFrame::Own)
                    .collect::<Vec<_>>();
                retained.extend(callback.active_suffix.iter().skip(1).cloned());
                cleanup.push(InputCleanup {
                    site: callback.adapter.site.clone(),
                    retained,
                    release: InputRelease::MappedSerializationError,
                    exits: vec![InputExit::PropagateError, InputExit::Unwind],
                });
            }
        }
        let contract = InputStackContract {
            root: InputFunction::Measure,
            frames: FUNCTIONS.iter().map(|function| (*function, None)).collect(),
            calls,
            recurrence,
            serialization,
            own_callbacks,
            dependencies: project_dependencies(&nodes),
            iterations,
            cleanup,
        };
        let census = functions
            .iter()
            .map(|(owner, source)| (*owner, original_calls(function_name(*owner), source.body())))
            .collect::<Vec<_>>();
        if !input_call_coverage(&census, &contract) {
            return Err(InputStackRefusal::SourceDrift(InputFunction::Measure));
        }
        Ok(contract)
    }

    pub(super) fn input_call_coverage(
        census: &[(InputFunction, Vec<super::OriginalCall>)],
        contract: &InputStackContract,
    ) -> bool {
        if census.len() != FUNCTIONS.len() {
            return false;
        }
        for owner in FUNCTIONS {
            let mut rows = census.iter().filter(|(function, _)| function == owner);
            let Some((_, calls)) = rows.next() else {
                return false;
            };
            if rows.next().is_some()
                || calls
                    .iter()
                    .any(|call| call.function != function_name(*owner))
            {
                return false;
            }
            let other_owners = contract
                .calls
                .iter()
                .filter(|call| call.site.function == *owner)
                .map(|call| (call.site.expression.clone(), call.site.occurrence))
                .collect::<Vec<_>>();
            let dependencies = contract
                .dependencies
                .iter()
                .chain(iter::once(&contract.serialization.slot))
                .chain(contract.calls.iter().flat_map(|call| &call.arguments))
                .chain(
                    contract
                        .own_callbacks
                        .iter()
                        .map(|callback| &callback.adapter),
                )
                .chain(
                    contract
                        .own_callbacks
                        .iter()
                        .flat_map(|callback| &callback.nested_slots),
                );
            let slots = dependencies
                .filter(|slot| slot.site.function == *owner)
                .map(|slot| {
                    (
                        slot.site.expression.clone(),
                        slot.site.occurrence,
                        slot.operation,
                    )
                })
                .collect::<Vec<_>>();
            if !super::calls_have_stack_coverage(calls, &other_owners, &slots) {
                return false;
            }
        }
        true
    }

    fn own_target(node: &Node<'_>) -> Option<InputFunction> {
        FUNCTIONS.iter().copied().find(|function| {
            let (_, owner, name) = identity(*function);
            if let Expr::MethodCall(call) = node.expression {
                let receiver = tokens(&call.receiver);
                let original_binding = (node.site.function == InputFunction::Measure
                    && receiver == "measurement")
                    || (identity(node.site.function).1 == Some("InputMeasurement")
                        && receiver == "self");
                original_binding && owner == Some("InputMeasurement") && call.method == name
            } else if let Expr::Call(call) = node.expression {
                identity(node.site.function).0 == SourceRole::Input
                    && owner.is_none()
                    && tokens(&call.func) == name
            } else {
                false
            }
        })
    }

    fn project_calls(nodes: &[Node<'_>]) -> Result<Vec<InputCall>, InputStackRefusal> {
        let mut calls = Vec::new();
        for node in nodes {
            let Some(target) = own_target(node) else {
                continue;
            };
            let mut arguments = Vec::new();
            if let Expr::MethodCall(call) = node.expression {
                for argument in &call.args {
                    if method(argument, "len") {
                        arguments.push(dependency(
                            original(nodes, node.site.function, argument)?,
                            "str::len",
                        ));
                    }
                }
            }
            calls.push(InputCall {
                site: node.site.clone(),
                target,
                arguments,
                exit: node.exit,
            });
        }
        Ok(calls)
    }

    fn paths_to(calls: &[InputCall], target: InputFunction) -> Vec<Vec<InputFunction>> {
        // Canonical caller suffixes only. Repeated Visit frames and both child
        // descents are retained separately by the checked recurrence record.
        let mut pending = vec![vec![InputFunction::Measure]];
        let mut result = Vec::new();
        while let Some(path) = pending.pop() {
            let Some(owner) = path.last() else {
                continue;
            };
            if *owner == target {
                if !result.contains(&path) {
                    result.push(path);
                }
                continue;
            }
            for call in calls
                .iter()
                .filter(|call| call.site.function == *owner && !path.contains(&call.target))
            {
                let mut next = path.clone();
                next.push(call.target);
                pending.push(next);
            }
        }
        result.sort_by_key(Vec::len);
        result
    }

    fn path_to(
        calls: &[InputCall],
        target: InputFunction,
    ) -> Result<Vec<InputFunction>, InputStackRefusal> {
        paths_to(calls, target)
            .into_iter()
            .next()
            .ok_or(InputStackRefusal::SourceDrift(target))
    }

    fn project_recurrence(
        nodes: &[Node<'_>],
        calls: &[InputCall],
    ) -> Result<InputRecurrence, InputStackRefusal> {
        let entry = calls
            .iter()
            .find(|call| {
                call.site.function == InputFunction::Measure && call.target == InputFunction::Visit
            })
            .ok_or(InputStackRefusal::SourceDrift(InputFunction::Measure))?;
        let mut descents = Vec::new();
        let mut container_entry = None;
        for node in nodes
            .iter()
            .filter(|node| node.site.function == InputFunction::Visit)
        {
            if own_target(node) == Some(InputFunction::EnterContainer) {
                container_entry = Some(node.site.clone());
            }
            if let Expr::ForLoop(iteration) = node.expression {
                let mut body = Vec::new();
                block_nodes(
                    InputFunction::Visit,
                    &iteration.body,
                    InputExit::Return,
                    &mut body,
                )?;
                for child_call in body
                    .iter()
                    .filter(|child| own_target(child) == Some(InputFunction::Visit))
                {
                    descents.push(InputDescent {
                        call: original(nodes, InputFunction::Visit, child_call.expression)?
                            .site
                            .clone(),
                        container_entry: container_entry
                            .clone()
                            .ok_or(InputStackRefusal::SourceDrift(InputFunction::Visit))?,
                        child: if matches!(iteration.pat.as_ref(), syn::Pat::Ident(_)) {
                            InputChild::ArrayElement
                        } else if matches!(iteration.pat.as_ref(), syn::Pat::Tuple(_)) {
                            InputChild::ObjectValueNotKey
                        } else {
                            return Err(InputStackRefusal::SourceDrift(InputFunction::Visit));
                        },
                    });
                }
            }
        }
        let enter = InputFunction::EnterContainer;
        Ok(InputRecurrence {
            entry: entry.site.clone(),
            descents,
            increment: selected(nodes, enter, |node| method(node.expression, "checked_add"))?
                .site
                .clone(),
            rejection: selected(nodes, enter, |node| {
                matches!(node.expression, Expr::Binary(_))
            })?
            .site
            .clone(),
            returned_depth: selected(nodes, enter, |node| {
                callee(node.expression).as_deref() == Some("Ok")
            })?
            .site
            .clone(),
            // The exact checked-add/reject/return profile establishes D+1,
            // including a rejected container's visit at D=0. Keys never recurse.
            bound: InputVisitBound::ContainerLimitPlusRoot,
            depth_zero_scalar: path_to(calls, InputFunction::Visit)?,
            depth_zero_rejected_container: path_to(calls, enter)?,
        })
    }

    fn project_serialization(
        nodes: &[Node<'_>],
        calls: &[InputCall],
    ) -> Result<InputSerialization, InputStackRefusal> {
        let writer = selected(nodes, InputFunction::SerializedBytes, |node| {
            callee(node.expression).as_deref() == Some("serde_json :: to_writer")
        })?;
        let slot = dependency(
            writer,
            "serde_json::to_writer (including provided Write protocol)",
        );
        Ok(InputSerialization {
            callers: paths_to(calls, InputFunction::SerializedBytes),
            callbacks: [
                (CounterCallback::Write, InputFunction::CounterWrite),
                (
                    CounterCallback::FlushProtocolOnly,
                    InputFunction::CounterFlush,
                ),
            ]
            .into_iter()
            .map(|(kind, function)| {
                (
                    kind,
                    vec![
                        InputFrame::WholeOperation(slot.site.clone()),
                        InputFrame::Own(function),
                    ],
                )
            })
            .collect(),
            slot,
        })
    }

    fn project_callbacks(nodes: &[Node<'_>]) -> Result<Vec<InputOwnCallback>, InputStackRefusal> {
        let mut callbacks = Vec::new();
        for owner in [
            InputFunction::CheckStringLen,
            InputFunction::CounterWrite,
            InputFunction::ChargeString,
            InputFunction::Visit,
        ] {
            // Receiver evaluation finishes before adapter/callback activation.
            // In particular map_err cannot retain a returned serializer frame.
            for node in nodes.iter().filter(|node| node.site.function == owner) {
                let Expr::MethodCall(call) = node.expression else {
                    continue;
                };
                let operation = match call.method.to_string().as_str() {
                    "and_then" => "Option::and_then",
                    "ok_or_else" => "Option::ok_or_else",
                    "map_err" => "Result::map_err",
                    _ => continue,
                };
                let Some(Expr::Closure(closure)) = call.args.first() else {
                    return Err(InputStackRefusal::SourceDrift(owner));
                };
                let closure_expression = call
                    .args
                    .first()
                    .ok_or(InputStackRefusal::SourceDrift(owner))?;
                let site = original(nodes, owner, closure_expression)?.site.clone();
                let body = original(nodes, owner, &closure.body)?;
                let nested = match operation {
                    "Option::and_then" => dependency(body, "u64::checked_add"),
                    "Option::ok_or_else" => dependency(body, "io::Error::other"),
                    _ => dependency(
                        original(nodes, owner, closure_expression)?,
                        "serde_json::Error retirement at callback exit",
                    ),
                };
                callbacks.push(InputOwnCallback {
                    active_suffix: vec![
                        InputFrame::Own(owner),
                        InputFrame::WholeOperation(node.site.clone()),
                        InputFrame::OwnCallback(site.clone()),
                    ],
                    site,
                    bytes: None,
                    body: body.site.clone(),
                    adapter: dependency(node, operation),
                    nested_slots: vec![nested],
                });
            }
        }
        Ok(callbacks)
    }

    fn project_dependencies(nodes: &[Node<'_>]) -> Vec<InputDependency> {
        let mut dependencies = Vec::new();
        for owner in [
            InputFunction::ChargeBytes,
            InputFunction::ChargeNode,
            InputFunction::CheckStringLen,
            InputFunction::EnterContainer,
            InputFunction::SerializedBytes,
            InputFunction::CounterWrite,
        ] {
            for node in nodes.iter().filter(|node| node.site.function == owner) {
                let operation = match owner {
                    InputFunction::ChargeBytes | InputFunction::ChargeNode => {
                        method(node.expression, "checked_add")
                            .then_some("u64::checked_add / Option::ok_or")
                    }
                    InputFunction::CheckStringLen => string_dependency(node.expression),
                    InputFunction::EnterContainer => {
                        if method(node.expression, "checked_add") {
                            Some("u32::checked_add / Option::ok_or")
                        } else if method(node.expression, "max") {
                            Some("u32::max")
                        } else {
                            None
                        }
                    }
                    InputFunction::SerializedBytes => (callee(node.expression).as_deref()
                        == Some("Counter :: default"))
                    .then_some("Counter::default (fresh zero)"),
                    InputFunction::CounterWrite => {
                        if method(node.expression, "ok") {
                            Some("u64::try_from / Result::ok")
                        } else if method(node.expression, "len") {
                            Some("slice::len")
                        } else {
                            None
                        }
                    }
                    InputFunction::Measure
                    | InputFunction::Visit
                    | InputFunction::ChargeString
                    | InputFunction::CounterFlush => None,
                };
                if let Some(operation_name) = operation {
                    dependencies.push(dependency(node, operation_name));
                }
            }
        }
        dependencies
    }

    fn string_dependency(expression: &Expr) -> Option<&'static str> {
        let Expr::MethodCall(call) = expression else {
            return None;
        };
        if call.method == "ok" {
            Some("u64::try_from / Result::ok")
        } else if call.method == "ok_or" && method(&call.receiver, "and_then") {
            Some("Option::ok_or")
        } else if call.method == "checked_sub" {
            Some("u64::checked_sub / Option::ok_or")
        } else {
            None
        }
    }

    fn returning_exits() -> Vec<InputExit> {
        vec![
            InputExit::Return,
            InputExit::PropagateError,
            InputExit::Unwind,
        ]
    }

    fn project_iterations(
        nodes: &[Node<'_>],
        calls: &[InputCall],
    ) -> Result<(Vec<InputIteration>, Vec<InputCleanup>), InputStackRefusal> {
        let mut iterations = Vec::new();
        let mut cleanup = Vec::new();
        for node in nodes
            .iter()
            .filter(|node| node.site.function == InputFunction::Visit)
        {
            let Expr::ForLoop(iteration) = node.expression else {
                continue;
            };
            let (release, construction, next, retirement) =
                if matches!(iteration.pat.as_ref(), syn::Pat::Ident(_)) {
                    // The slice label names only the protocol. The exact Value::Array
                    // binding is &Vec<Value>; its IntoIterator forwarding, construction,
                    // next and retirement all remain in these unpriced whole operations.
                    (
                        InputRelease::BorrowedArrayIterator,
                        "IntoIterator::into_iter(&[Value])",
                        "Iterator::next (borrowed array slice)",
                        "borrowed array iterator retirement",
                    )
                } else if matches!(iteration.pat.as_ref(), syn::Pat::Tuple(_)) {
                    (
                        InputRelease::BorrowedObjectIterator,
                        "IntoIterator::into_iter(&serde_json::Map)",
                        "Iterator::next (borrowed serde_json::Map entries)",
                        "borrowed object iterator retirement",
                    )
                } else {
                    return Err(InputStackRefusal::SourceDrift(InputFunction::Visit));
                };
            iterations.push(InputIteration {
                site: node.site.clone(),
                construction: dependency(node, construction),
                next: dependency(node, next),
                retirement: dependency(node, retirement),
            });
            cleanup.push(InputCleanup {
                site: node.site.clone(),
                release,
                retained: path_to(calls, InputFunction::Visit)?
                    .into_iter()
                    .map(InputFrame::Own)
                    .collect(),
                exits: returning_exits(),
            });
        }
        Ok((iterations, cleanup))
    }
}

// Conditional native/budget boundary DATA only. This does not compose the
// input internals, expiry bodies, validation body/dispatch, helpers or cleanup.
#[cfg(test)]
mod native_budget {
    use super::{CapturedSeed, FrameBytes, SourceRole, ValidationView, handoff};
    use crate::schema_validation::{
        operations::{
            premises::{TargetFact, TargetRequirement},
            source_syntax::{OriginalCall, original_calls, tokens},
        },
        work,
    };
    use quote::ToTokens;
    use syn::visit_mut::{self, VisitMut};

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Function {
        Native,
        Budget,
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub(in crate::schema_validation) enum Frame {
        Native,
        MeasureInput,
        Budget,
        ValidationCallback,
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Site {
        NativeExpiryBefore,
        MeasureInput,
        Evaluate,
        BudgetExpiry,
        ValidationCallback,
        NativeExpiryAfter,
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum EarlyReturn {
        NativeDeadline,
        InitializationUnavailable,
        OwnerUnavailable,
        WasmUnavailable,
        InputRejected,
        BudgetDeadline,
        CostOverflow,
        ZeroWork,
        SingleWork,
        Scratch,
        AggregateWork,
    }

    #[derive(Debug, Eq, PartialEq)]
    struct Alternative {
        reason: EarlyReturn,
        last_returned: Site,
        not_entered: Vec<Site>,
    }

    #[derive(Debug, Eq, PartialEq)]
    struct Contract {
        frames: Vec<(Frame, Option<FrameBytes>)>,
        // Only known own frames at each boundary. Expiry callback bodies are
        // opaque; MeasureInput stops at the existing input projection's root.
        active: Vec<(Site, Vec<Frame>)>,
        returned_before_enter: Vec<(Site, Site)>,
        // Source alternatives before validation, not a complete exit/cleanup
        // schedule or a claim that every cfg branch exists in one artifact.
        early_returns: Vec<Alternative>,
    }

    #[derive(Debug, Eq, PartialEq)]
    enum Refusal {
        NotDerived,
        MissingFunction(Function),
        DuplicateFunction(Function),
        Order(Function),
        CallbackDrift(Function),
    }

    // Interpret only the existing closed profiles. Calls/ordering are selected
    // from original bodies; the independent expected() contract is test-only.
    fn derive(definitions: &[(SourceRole, syn::Item)]) -> Result<Contract, Refusal> {
        let select = |function| {
            let (role, owner, name) = match function {
                Function::Native => (SourceRole::Native, None, "validate_native_parameters"),
                Function::Budget => (SourceRole::Budget, Some("SchemaWorkBudget"), "evaluate"),
            };
            work::stack_function(definitions, role, owner, name).map_err(|error| match error {
                work::StackSelectionRefusal::Missing => Refusal::MissingFunction(function),
                work::StackSelectionRefusal::Duplicate => Refusal::DuplicateFunction(function),
            })
        };
        // Select both functions before interpreting either one: another impl
        // member must not mask a missing/duplicate evaluate method.
        let native = select(Function::Native)?;
        let budget = select(Function::Budget)?;
        let native_calls = original_calls("native", native.body());
        let budget_calls = original_calls("budget", budget.body());
        let native_sites = native_sites(&native_calls)?;
        check_callback(&native_calls, native.profile_body())?;
        check_budget_order(&budget_calls)?;
        if !native.matches_profile()
            || !budget.matches_profile()
            || !work::stack_profile_matches(definitions, SourceRole::Native)
            || !work::stack_profile_matches(definitions, SourceRole::Budget)
        {
            return Err(Refusal::NotDerived);
        }
        let mut contract = Contract {
            frames: Vec::new(),
            active: Vec::new(),
            returned_before_enter: Vec::new(),
            early_returns: pre_validation_returns(),
        };
        project_sites(&native_sites, &mut contract)?;
        for (_, path) in &contract.active {
            for frame in path {
                if !contract.frames.contains(&(*frame, None)) {
                    contract.frames.push((*frame, None));
                }
            }
        }
        Ok(contract)
    }

    pub(super) fn source_data(
        definitions: &[(SourceRole, syn::Item)],
    ) -> Result<super::CoordinatorStackData, super::CoordinatorStackRefusal> {
        let contract =
            derive(definitions).map_err(|_error| super::CoordinatorStackRefusal::SourceProfile)?;
        Ok(super::CoordinatorStackData {
            callback_stack: callback_stack_data(definitions),
            frames: contract
                .frames
                .iter()
                .map(|(frame, _bytes)| frame_name(*frame))
                .collect(),
            target_frames_unavailable: contract
                .frames
                .iter()
                .all(|(_frame, bytes)| bytes.is_none()),
            active_paths: contract
                .active
                .iter()
                .map(|(site, frames)| super::CoordinatorActivePath {
                    site: site_name(*site),
                    frames: frames.iter().map(|frame| frame_name(*frame)).collect(),
                })
                .collect(),
            returned_before_enter: contract
                .returned_before_enter
                .iter()
                .map(|(from, to)| (site_name(*from), site_name(*to)))
                .collect(),
            early_returns: contract
                .early_returns
                .iter()
                .map(|alternative| super::CoordinatorEarlyReturn {
                    reason: reason_name(alternative.reason),
                    last_returned: site_name(alternative.last_returned),
                    not_entered: alternative
                        .not_entered
                        .iter()
                        .map(|site| site_name(*site))
                        .collect(),
                })
                .collect(),
        })
    }

    const fn frame_name(frame: Frame) -> &'static str {
        match frame {
            Frame::Native => "validate_native_parameters",
            Frame::MeasureInput => "measure_schema_input",
            Frame::Budget => "SchemaWorkBudget::evaluate",
            Frame::ValidationCallback => "validation_callback",
        }
    }

    const fn site_name(site: Site) -> &'static str {
        match site {
            Site::NativeExpiryBefore => "native_expiry_before",
            Site::MeasureInput => "measure_input",
            Site::Evaluate => "evaluate",
            Site::BudgetExpiry => "budget_expiry",
            Site::ValidationCallback => "validation_callback",
            Site::NativeExpiryAfter => "native_expiry_after",
        }
    }

    const fn reason_name(reason: EarlyReturn) -> &'static str {
        match reason {
            EarlyReturn::NativeDeadline => "native_deadline",
            EarlyReturn::InitializationUnavailable => "initialization_unavailable",
            EarlyReturn::OwnerUnavailable => "owner_unavailable",
            EarlyReturn::WasmUnavailable => "wasm_unavailable",
            EarlyReturn::InputRejected => "input_rejected",
            EarlyReturn::BudgetDeadline => "budget_deadline",
            EarlyReturn::CostOverflow => "cost_overflow",
            EarlyReturn::ZeroWork => "zero_work",
            EarlyReturn::SingleWork => "single_work",
            EarlyReturn::Scratch => "scratch",
            EarlyReturn::AggregateWork => "aggregate_work",
        }
    }

    fn one_call<'a>(
        calls: &'a [OriginalCall],
        callee: &str,
        refusal: Refusal,
    ) -> Result<&'a OriginalCall, Refusal> {
        let mut matches = calls.iter().filter(|call| call.callee == callee);
        let Some(call) = matches.next() else {
            return Err(refusal);
        };
        if matches.next().is_some() {
            return Err(refusal);
        }
        Ok(call)
    }

    fn native_sites(calls: &[OriginalCall]) -> Result<Vec<Site>, Refusal> {
        let expiry = calls
            .iter()
            .filter(|call| call.callee == "expired")
            .collect::<Vec<_>>();
        let [before, after] = expiry.as_slice() else {
            return Err(Refusal::Order(Function::Native));
        };
        let measurement = one_call(
            calls,
            "measure_schema_input",
            Refusal::Order(Function::Native),
        )?;
        let evaluation = one_call(calls, "evaluate", Refusal::Order(Function::Native))?;
        if !(before.ordinal < measurement.ordinal
            && measurement.ordinal < evaluation.ordinal
            && evaluation.ordinal < after.ordinal)
        {
            return Err(Refusal::Order(Function::Native));
        }
        Ok(calls
            .iter()
            .filter_map(|call| {
                if call.ordinal == before.ordinal {
                    Some(Site::NativeExpiryBefore)
                } else if call.ordinal == measurement.ordinal {
                    Some(Site::MeasureInput)
                } else if call.ordinal == evaluation.ordinal {
                    Some(Site::Evaluate)
                } else if call.ordinal == after.ordinal {
                    Some(Site::NativeExpiryAfter)
                } else {
                    None
                }
            })
            .collect())
    }

    fn check_callback(calls: &[OriginalCall], profile: &syn::Block) -> Result<(), Refusal> {
        let current = one_call(calls, "evaluate", Refusal::CallbackDrift(Function::Native))?;
        let profile_calls = original_calls("native profile", profile);
        let supported = one_call(&profile_calls, "evaluate", Refusal::NotDerived)?;
        match (current.arguments.as_slice(), supported.arguments.as_slice()) {
            ([_, _, actual], [_, _, expected]) if actual == expected => Ok(()),
            _ => Err(Refusal::CallbackDrift(Function::Native)),
        }
    }

    fn check_budget_order(calls: &[OriginalCall]) -> Result<(), Refusal> {
        let expiry = one_call(calls, "is_expired", Refusal::Order(Function::Budget))?;
        let validation = one_call(calls, "validate", Refusal::CallbackDrift(Function::Budget))?;
        if expiry.ordinal >= validation.ordinal {
            return Err(Refusal::Order(Function::Budget));
        }
        Ok(())
    }

    // The whole source profile establishes synchronous calls and these exact
    // refusal branches. This is conditional nesting, not dependency stack or
    // cleanup composition, and never supplies target bytes.
    fn project_sites(sites: &[Site], contract: &mut Contract) -> Result<(), Refusal> {
        let mut previous = None;
        for site in sites {
            if let Some(prior) = previous {
                contract.returned_before_enter.push((prior, *site));
            }
            previous = Some(*site);
            let mut path = vec![Frame::Native];
            match site {
                Site::MeasureInput => path.push(Frame::MeasureInput),
                Site::Evaluate => path.push(Frame::Budget),
                Site::NativeExpiryBefore | Site::NativeExpiryAfter => {}
                Site::BudgetExpiry | Site::ValidationCallback => {
                    return Err(Refusal::NotDerived);
                }
            }
            contract.active.push((*site, path));
            if *site == Site::Evaluate {
                contract
                    .active
                    .push((Site::BudgetExpiry, vec![Frame::Native, Frame::Budget]));
                contract.active.push((
                    Site::ValidationCallback,
                    vec![Frame::Native, Frame::Budget, Frame::ValidationCallback],
                ));
                contract
                    .returned_before_enter
                    .push((Site::BudgetExpiry, Site::ValidationCallback));
            }
        }
        Ok(())
    }

    fn pre_validation_returns() -> Vec<Alternative> {
        let mut alternatives = [
            EarlyReturn::NativeDeadline,
            EarlyReturn::InitializationUnavailable,
            EarlyReturn::OwnerUnavailable,
            EarlyReturn::WasmUnavailable,
        ]
        .into_iter()
        .map(|reason| {
            alternative(
                reason,
                Site::NativeExpiryBefore,
                &[Site::MeasureInput, Site::Evaluate, Site::ValidationCallback],
            )
        })
        .collect::<Vec<_>>();
        alternatives.push(alternative(
            EarlyReturn::InputRejected,
            Site::MeasureInput,
            &[Site::Evaluate, Site::ValidationCallback],
        ));
        alternatives.extend(
            [
                EarlyReturn::BudgetDeadline,
                EarlyReturn::CostOverflow,
                EarlyReturn::ZeroWork,
                EarlyReturn::SingleWork,
                EarlyReturn::Scratch,
                EarlyReturn::AggregateWork,
            ]
            .into_iter()
            .map(|reason| alternative(reason, Site::BudgetExpiry, &[Site::ValidationCallback])),
        );
        alternatives
    }

    fn alternative(reason: EarlyReturn, last_returned: Site, not_entered: &[Site]) -> Alternative {
        Alternative {
            reason,
            last_returned,
            not_entered: not_entered.to_vec(),
        }
    }

    fn expected() -> Contract {
        use EarlyReturn::{
            AggregateWork, BudgetDeadline, CostOverflow, InitializationUnavailable, InputRejected,
            NativeDeadline, OwnerUnavailable, Scratch, SingleWork, WasmUnavailable, ZeroWork,
        };
        use Frame::{Budget, MeasureInput, Native, ValidationCallback};
        Contract {
            frames: vec![
                (Native, None),
                (MeasureInput, None),
                (Budget, None),
                (ValidationCallback, None),
            ],
            active: vec![
                (Site::NativeExpiryBefore, vec![Native]),
                (Site::MeasureInput, vec![Native, MeasureInput]),
                (Site::Evaluate, vec![Native, Budget]),
                (Site::BudgetExpiry, vec![Native, Budget]),
                (
                    Site::ValidationCallback,
                    vec![Native, Budget, ValidationCallback],
                ),
                (Site::NativeExpiryAfter, vec![Native]),
            ],
            returned_before_enter: vec![
                (Site::NativeExpiryBefore, Site::MeasureInput),
                (Site::MeasureInput, Site::Evaluate),
                (Site::BudgetExpiry, Site::ValidationCallback),
                (Site::Evaluate, Site::NativeExpiryAfter),
            ],
            early_returns: vec![
                alternative(
                    NativeDeadline,
                    Site::NativeExpiryBefore,
                    &[Site::MeasureInput, Site::Evaluate, Site::ValidationCallback],
                ),
                alternative(
                    InitializationUnavailable,
                    Site::NativeExpiryBefore,
                    &[Site::MeasureInput, Site::Evaluate, Site::ValidationCallback],
                ),
                alternative(
                    OwnerUnavailable,
                    Site::NativeExpiryBefore,
                    &[Site::MeasureInput, Site::Evaluate, Site::ValidationCallback],
                ),
                alternative(
                    WasmUnavailable,
                    Site::NativeExpiryBefore,
                    &[Site::MeasureInput, Site::Evaluate, Site::ValidationCallback],
                ),
                alternative(
                    InputRejected,
                    Site::MeasureInput,
                    &[Site::Evaluate, Site::ValidationCallback],
                ),
                alternative(
                    BudgetDeadline,
                    Site::BudgetExpiry,
                    &[Site::ValidationCallback],
                ),
                alternative(
                    CostOverflow,
                    Site::BudgetExpiry,
                    &[Site::ValidationCallback],
                ),
                alternative(ZeroWork, Site::BudgetExpiry, &[Site::ValidationCallback]),
                alternative(SingleWork, Site::BudgetExpiry, &[Site::ValidationCallback]),
                alternative(Scratch, Site::BudgetExpiry, &[Site::ValidationCallback]),
                alternative(
                    AggregateWork,
                    Site::BudgetExpiry,
                    &[Site::ValidationCallback],
                ),
            ],
        }
    }

    #[derive(Clone, Copy, Debug)]
    enum Edit {
        Missing(Function),
        Duplicate(Function),
        InputAfterEvaluate,
        ExpiryAfterValidation,
        NativeCallback,
        BudgetCallback,
    }

    // Test edits of matched syntax DATA, not a source reader or body parser.
    fn location(
        definitions: &[(SourceRole, syn::Item)],
        owner: Function,
    ) -> (usize, Option<usize>) {
        let mut found = Vec::new();
        for (index, (role, source_item)) in definitions.iter().enumerate() {
            match (owner, role, source_item) {
                (Function::Native, SourceRole::Native, syn::Item::Fn(function))
                    if function.sig.ident == "validate_native_parameters" =>
                {
                    found.push((index, None));
                }
                (Function::Budget, SourceRole::Budget, syn::Item::Impl(implementation))
                    if tokens(&implementation.self_ty) == "SchemaWorkBudget" =>
                {
                    for (member, method_item) in implementation.items.iter().enumerate() {
                        if let syn::ImplItem::Fn(method) = method_item
                            && method.sig.ident == "evaluate"
                        {
                            found.push((index, Some(member)));
                        }
                    }
                }
                _ => {}
            }
        }
        assert_eq!(
            found.len(),
            1,
            "unique original native/budget owner: {owner:?}"
        );
        found[0]
    }

    fn local_index(block: &syn::Block, name: &str) -> usize {
        let indices = block
            .stmts
            .iter()
            .enumerate()
            .filter_map(|(index, statement)| {
                matches!(statement, syn::Stmt::Local(local)
                    if matches!(&local.pat, syn::Pat::Ident(binding) if binding.ident == name))
                .then_some(index)
            })
            .collect::<Vec<_>>();
        assert_eq!(indices.len(), 1, "unique original native local: {name}");
        indices[0]
    }

    fn native_block(block: &mut syn::Block) -> &mut syn::Block {
        let mut blocks = block.stmts.iter_mut().filter_map(|statement| {
            if let syn::Stmt::Expr(syn::Expr::Block(branch), _) = statement
                && branch.block.stmts.iter().any(|inner_statement| {
                    matches!(inner_statement, syn::Stmt::Local(local)
                        if matches!(&local.pat, syn::Pat::Ident(binding) if binding.ident == "stats"))
                })
            {
                Some(&mut branch.block)
            } else {
                None
            }
        });
        let selected = blocks.next().unwrap();
        assert!(blocks.next().is_none(), "unique original native cfg branch");
        selected
    }

    fn edit_block(block: &mut syn::Block, edit: Edit) {
        match edit {
            Edit::InputAfterEvaluate => {
                let branch = native_block(block);
                let measurement = local_index(branch, "stats");
                let evaluation = local_index(branch, "valid");
                assert!(
                    measurement < evaluation,
                    "original measurement precedes evaluate"
                );
                // Deliberately reordered AST DATA, never compiled as a fixture.
                branch.stmts.swap(measurement, evaluation);
            }
            Edit::ExpiryAfterValidation | Edit::BudgetCallback => {
                let tail = block.stmts.last_mut().unwrap();
                let original = syn::Stmt::Expr(syn::parse_quote!(Ok(validate())), None);
                assert_eq!(tokens(tail), tokens(&original));
                if matches!(edit, Edit::ExpiryAfterValidation) {
                    *tail = syn::Stmt::Expr(syn::parse_quote!(Ok(validated)), None);
                    block
                        .stmts
                        .insert(0, syn::parse_quote!(let validated = validate();));
                } else {
                    *tail = syn::Stmt::Expr(syn::parse_quote!(Ok(false)), None);
                }
            }
            Edit::NativeCallback => {
                let branch = native_block(block);
                let evaluation_index = local_index(branch, "valid");
                let syn::Stmt::Local(local) = &mut branch.stmts[evaluation_index] else {
                    panic!("original valid binding");
                };
                let syn::Expr::Try(propagate) = local.init.as_mut().unwrap().expr.as_mut() else {
                    panic!("original evaluate error propagation");
                };
                let syn::Expr::MethodCall(mapping) = propagate.expr.as_mut() else {
                    panic!("original evaluate error mapper");
                };
                let syn::Expr::MethodCall(evaluation) = mapping.receiver.as_mut() else {
                    panic!("original budget evaluate call");
                };
                assert_eq!(mapping.method, "map_err");
                assert_eq!(evaluation.method, "evaluate");
                assert_eq!(evaluation.args.len(), 3);
                let original: syn::Expr = syn::parse_quote!(|| {
                    super::staging::validate_native(owner, value).unwrap_or_else(|| {
                        available = false;
                        false
                    })
                });
                assert_eq!(tokens(&evaluation.args[2]), tokens(&original));
                evaluation.args[2] = syn::parse_quote!(|| false);
            }
            Edit::Missing(_) | Edit::Duplicate(_) => panic!("definition edit, not block edit"),
        }
    }

    fn edit_definitions(definitions: &mut Vec<(SourceRole, syn::Item)>, edit: Edit) {
        let owner = match edit {
            Edit::Missing(owner) | Edit::Duplicate(owner) => owner,
            Edit::InputAfterEvaluate | Edit::NativeCallback => Function::Native,
            Edit::ExpiryAfterValidation | Edit::BudgetCallback => Function::Budget,
        };
        let (index, method_index) = location(definitions, owner);
        if let Some(member) = method_index {
            let syn::Item::Impl(implementation) = &mut definitions[index].1 else {
                panic!("original budget impl");
            };
            match edit {
                Edit::Missing(_) => {
                    implementation.items.remove(member);
                }
                Edit::Duplicate(_) => {
                    implementation
                        .items
                        .push(implementation.items[member].clone());
                }
                Edit::InputAfterEvaluate
                | Edit::ExpiryAfterValidation
                | Edit::NativeCallback
                | Edit::BudgetCallback => {
                    let syn::ImplItem::Fn(method) = &mut implementation.items[member] else {
                        panic!("original budget method");
                    };
                    edit_block(&mut method.block, edit);
                }
            }
        } else {
            match edit {
                Edit::Missing(_) => {
                    definitions.remove(index);
                }
                Edit::Duplicate(_) => {
                    definitions.push(definitions[index].clone());
                }
                Edit::InputAfterEvaluate
                | Edit::ExpiryAfterValidation
                | Edit::NativeCallback
                | Edit::BudgetCallback => {
                    let syn::Item::Fn(function) = &mut definitions[index].1 else {
                        panic!("original native function");
                    };
                    edit_block(&mut function.block, edit);
                }
            }
        }
    }

    fn syntax(definitions: &[(SourceRole, syn::Item)]) -> Vec<(SourceRole, String)> {
        definitions
            .iter()
            .map(|(role, item)| (*role, tokens(item)))
            .collect()
    }

    #[derive(Clone, Debug, Eq, PartialEq)]
    pub(in crate::schema_validation) struct CallbackSite {
        function: Function,
        expression: String,
        occurrence: usize,
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub(in crate::schema_validation) enum CallbackExit {
        Normal,
        ReturnedError,
        Unwind,
    }

    #[derive(Clone, Debug, Eq, PartialEq)]
    pub(in crate::schema_validation) struct CallbackSlot {
        site: CallbackSite,
        phase: &'static str,
        operation: &'static str,
        exits: [CallbackExit; 3],
        bytes: Option<FrameBytes>,
        target_binding: Option<String>,
    }

    #[derive(Clone, Debug, Eq, PartialEq)]
    pub(in crate::schema_validation) enum CallbackFrame {
        Main(Frame),
        Own {
            site: CallbackSite,
            // Validation aliases the existing fourth main frame.
            alias: Option<Frame>,
            bytes: Option<FrameBytes>,
        },
        WholeOperation(CallbackSlot),
        RequiredCallerExpiry {
            invocation: CallbackSite,
            body: Option<CallbackSite>,
            bytes: Option<FrameBytes>,
        },
    }

    #[derive(Clone, Debug, Eq, PartialEq)]
    pub(in crate::schema_validation) struct CallbackPath {
        site: CallbackSite,
        active: Vec<CallbackFrame>,
        nested: Vec<CallbackSlot>,
        cleanup: Option<CallbackSlot>,
    }

    #[derive(Clone, Debug, Eq, PartialEq)]
    pub(in crate::schema_validation) struct CallbackStackContract {
        paths: Vec<CallbackPath>,
        // Evaluations finish before the named callee/adapter is entered.
        before: Vec<(CallbackSite, CallbackSite)>,
        bindings: Vec<(CallbackSite, CallbackSite)>,
        own_calls: Vec<(CallbackSite, Vec<CallbackFrame>)>,
        failure_skips: Vec<(CallbackSite, Vec<CallbackSite>)>,
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub(in crate::schema_validation) enum CallbackStackRefusal {
        NotDerived,
        SourceProfile,
    }

    struct CallbackSource<'a> {
        function: Function,
        body: &'a syn::Block,
        expressions: Vec<String>,
    }

    struct CallbackExpressions {
        expressions: Vec<String>,
    }

    impl VisitMut for CallbackExpressions {
        fn visit_expr_mut(&mut self, i: &mut syn::Expr) {
            self.expressions.push(tokens(i));
            visit_mut::visit_expr_mut(self, i);
        }
    }

    impl<'a> CallbackSource<'a> {
        fn new(function: Function, body: &'a syn::Block) -> Self {
            let mut syntax = body.clone();
            let mut census = CallbackExpressions {
                expressions: Vec::new(),
            };
            census.visit_block_mut(&mut syntax);
            Self {
                function,
                body,
                expressions: census.expressions,
            }
        }

        fn site(&self, syntax: &impl ToTokens) -> Result<CallbackSite, CallbackStackRefusal> {
            self.occurrence(syntax, 0, 1)
        }

        fn occurrence(
            &self,
            syntax: &impl ToTokens,
            occurrence: usize,
            population: usize,
        ) -> Result<CallbackSite, CallbackStackRefusal> {
            let expression = tokens(syntax);
            if occurrence >= population
                || self
                    .expressions
                    .iter()
                    .filter(|actual| *actual == &expression)
                    .count()
                    != population
            {
                return Err(CallbackStackRefusal::SourceProfile);
            }
            Ok(CallbackSite {
                function: self.function,
                expression,
                occurrence,
            })
        }
    }

    fn callback_native_branch(block: &syn::Block) -> Result<&syn::Block, CallbackStackRefusal> {
        let mut branches = block.stmts.iter().filter_map(|statement| {
            let syn::Stmt::Expr(syn::Expr::Block(branch), _) = statement else {
                return None;
            };
            branch
                .block
                .stmts
                .iter()
                .any(|inner| {
                    matches!(inner, syn::Stmt::Local(local)
                    if matches!(&local.pat, syn::Pat::Ident(name) if name.ident == "stats"))
                })
                .then_some(&branch.block)
        });
        let branch = branches.next().ok_or(CallbackStackRefusal::SourceProfile)?;
        if branches.next().is_some() {
            return Err(CallbackStackRefusal::SourceProfile);
        }
        Ok(branch)
    }

    fn callback_local<'a>(
        block: &'a syn::Block,
        name: &str,
    ) -> Result<&'a syn::Expr, CallbackStackRefusal> {
        let mut locals = block.stmts.iter().filter_map(|statement| {
            let syn::Stmt::Local(local) = statement else {
                return None;
            };
            matches!(&local.pat, syn::Pat::Ident(binding) if binding.ident == name).then_some(local)
        });
        let binding = locals.next().ok_or(CallbackStackRefusal::SourceProfile)?;
        if locals.next().is_some() {
            return Err(CallbackStackRefusal::SourceProfile);
        }
        binding
            .init
            .as_ref()
            .map(|initializer| initializer.expr.as_ref())
            .ok_or(CallbackStackRefusal::SourceProfile)
    }

    fn callback_method(
        expression: &syn::Expr,
    ) -> Result<&syn::ExprMethodCall, CallbackStackRefusal> {
        let value = if let syn::Expr::Try(propagation) = expression {
            propagation.expr.as_ref()
        } else {
            expression
        };
        let syn::Expr::MethodCall(method) = value else {
            return Err(CallbackStackRefusal::SourceProfile);
        };
        Ok(method)
    }

    fn callback_closure(
        call: &syn::ExprMethodCall,
        argument: usize,
    ) -> Result<&syn::ExprClosure, CallbackStackRefusal> {
        let Some(syn::Expr::Closure(body)) = call.args.iter().nth(argument) else {
            return Err(CallbackStackRefusal::SourceProfile);
        };
        Ok(body)
    }

    fn callback_block(expression: &syn::Expr) -> Result<&syn::Block, CallbackStackRefusal> {
        let syn::Expr::Block(block) = expression else {
            return Err(CallbackStackRefusal::SourceProfile);
        };
        Ok(&block.block)
    }

    fn callback_tail(block: &syn::Block) -> Result<&syn::Expr, CallbackStackRefusal> {
        let Some(syn::Stmt::Expr(expression, None)) = block.stmts.last() else {
            return Err(CallbackStackRefusal::SourceProfile);
        };
        Ok(expression)
    }

    fn project_callback(
        source: &CallbackSource<'_>,
        body: &syn::ExprClosure,
        active: &[CallbackFrame],
        adapter: Option<(&syn::ExprMethodCall, &'static str)>,
        nested: Vec<CallbackSlot>,
        alias: Option<Frame>,
    ) -> Result<CallbackPath, CallbackStackRefusal> {
        let site = source.site(body)?;
        let mut frames = active.to_vec();
        if let Some((operation, name)) = adapter {
            frames.push(CallbackFrame::WholeOperation(callback_slot(
                source.site(operation)?,
                "callback_adapter",
                name,
            )));
        }
        frames.push(CallbackFrame::Own {
            site: site.clone(),
            alias,
            bytes: None,
        });
        Ok(CallbackPath {
            site: site.clone(),
            active: frames,
            nested,
            cleanup: Some(callback_slot(
                site,
                "callback_cleanup",
                "coordinator callback local/error cleanup whole operation",
            )),
        })
    }

    fn project_input_error_callback(
        source: &CallbackSource<'_>,
        branch: &syn::Block,
    ) -> Result<(CallbackPath, CallbackSite), CallbackStackRefusal> {
        let mapping = callback_method(callback_local(branch, "stats")?)?;
        let body = callback_closure(mapping, 0)?;
        let path = project_callback(
            source,
            body,
            &[CallbackFrame::Main(Frame::Native)],
            Some((mapping, "Result::map_err")),
            Vec::new(),
            None,
        )?;
        Ok((path, source.site(mapping.receiver.as_ref())?))
    }

    fn project_cost_callbacks(
        source: &CallbackSource<'_>,
        branch: &syn::Block,
    ) -> Result<(Vec<CallbackPath>, CallbackPath), CallbackStackRefusal> {
        let units_adapter = callback_method(callback_local(branch, "work")?)?;
        let bytes_adapter = callback_method(units_adapter.receiver.as_ref())?;
        let initial = callback_method(bytes_adapter.receiver.as_ref())?;
        let bytes = callback_closure(bytes_adapter, 0)?;
        let bytes_block = callback_block(bytes.body.as_ref())?;
        let nodes = callback_method(callback_local(bytes_block, "nodes")?)?;
        let sum = callback_method(callback_tail(bytes_block)?)?;
        let units = callback_closure(units_adapter, 0)?;
        let units_sum = callback_method(units.body.as_ref())?;
        let overflow = callback_method(callback_local(branch, "cost")?)?;
        let projected_adapter = callback_method(overflow.receiver.as_ref())?;
        let projected = callback_closure(projected_adapter, 0)?;
        let native = [CallbackFrame::Main(Frame::Native)];
        let paths = vec![
            project_callback(
                source,
                bytes,
                &native,
                Some((bytes_adapter, "Option::and_then")),
                vec![
                    callback_slot(source.site(nodes)?, "callback_nested", "u64::checked_mul"),
                    callback_slot(source.site(sum)?, "callback_nested", "u64::checked_add"),
                ],
                None,
            )?,
            project_callback(
                source,
                units,
                &native,
                Some((units_adapter, "Option::and_then")),
                vec![callback_slot(
                    source.site(units_sum)?,
                    "callback_nested",
                    "u64::checked_add",
                )],
                None,
            )?,
            project_callback(
                source,
                projected,
                &native,
                Some((projected_adapter, "Option::map")),
                Vec::new(),
                None,
            )?,
        ];
        let site = source.site(initial)?;
        let argument = CallbackPath {
            site: site.clone(),
            active: vec![
                CallbackFrame::Main(Frame::Native),
                CallbackFrame::WholeOperation(callback_slot(
                    site,
                    "call_argument",
                    "u64::checked_mul",
                )),
            ],
            nested: Vec::new(),
            cleanup: None,
        };
        Ok((paths, argument))
    }

    struct ValidationCallbackPaths {
        paths: Vec<CallbackPath>,
        evaluation: CallbackSite,
        dispatch: CallbackSite,
        forwarded: CallbackSite,
    }

    fn project_validation_callbacks(
        source: &CallbackSource<'_>,
        branch: &syn::Block,
    ) -> Result<ValidationCallbackPaths, CallbackStackRefusal> {
        let mapping = callback_method(callback_local(branch, "valid")?)?;
        let evaluation = callback_method(mapping.receiver.as_ref())?;
        let validation_body = callback_closure(evaluation, 2)?;
        let unavailability = callback_method(callback_tail(callback_block(
            validation_body.body.as_ref(),
        )?)?)?;
        let fallback = callback_closure(unavailability, 0)?;
        let error = callback_closure(mapping, 0)?;
        let validation = project_callback(
            source,
            validation_body,
            &[
                CallbackFrame::Main(Frame::Native),
                CallbackFrame::Main(Frame::Budget),
            ],
            None,
            Vec::new(),
            Some(Frame::ValidationCallback),
        )?;
        let unavailable = project_callback(
            source,
            fallback,
            &validation.active,
            Some((unavailability, "Option::unwrap_or_else")),
            Vec::new(),
            None,
        )?;
        let mapped_error = project_callback(
            source,
            error,
            &[CallbackFrame::Main(Frame::Native)],
            Some((mapping, "Result::map_err")),
            Vec::new(),
            None,
        )?;
        let forwarded = evaluation
            .args
            .iter()
            .nth(1)
            .ok_or(CallbackStackRefusal::SourceProfile)?;
        Ok(ValidationCallbackPaths {
            paths: vec![validation, unavailable, mapped_error],
            evaluation: source.site(evaluation)?,
            dispatch: source.site(unavailability.receiver.as_ref())?,
            forwarded: source.site(forwarded)?,
        })
    }

    fn project_budget_error_callback(
        source: &CallbackSource<'_>,
    ) -> Result<(CallbackPath, CallbackSite), CallbackStackRefusal> {
        let mapping = callback_method(callback_local(source.body, "cost")?)?;
        let body = callback_closure(mapping, 0)?;
        let path = project_callback(
            source,
            body,
            &[
                CallbackFrame::Main(Frame::Native),
                CallbackFrame::Main(Frame::Budget),
            ],
            Some((mapping, "Result::map_err")),
            Vec::new(),
            None,
        )?;
        let syn::Expr::Call(returned) = callback_tail(source.body)? else {
            return Err(CallbackStackRefusal::SourceProfile);
        };
        let invocation = returned
            .args
            .first()
            .ok_or(CallbackStackRefusal::SourceProfile)?;
        Ok((path, source.site(invocation)?))
    }

    fn callback_expiry_call<'a>(
        block: &'a syn::Block,
        parameter: &str,
    ) -> Result<&'a syn::Expr, CallbackStackRefusal> {
        let mut calls = block.stmts.iter().filter_map(|statement| {
            let syn::Stmt::Expr(syn::Expr::If(branch), _) = statement else {
                return None;
            };
            let syn::Expr::Call(call) = branch.cond.as_ref() else {
                return None;
            };
            let syn::Expr::Path(callee) = call.func.as_ref() else {
                return None;
            };
            (callee.qself.is_none() && callee.path.is_ident(parameter))
                .then_some(branch.cond.as_ref())
        });
        let call = calls.next().ok_or(CallbackStackRefusal::SourceProfile)?;
        if calls.next().is_some() {
            return Err(CallbackStackRefusal::SourceProfile);
        }
        Ok(call)
    }

    fn project_expiry_paths(
        native: &CallbackSource<'_>,
        budget: &CallbackSource<'_>,
        branch: &syn::Block,
    ) -> Result<Vec<CallbackPath>, CallbackStackRefusal> {
        let before = native.occurrence(callback_expiry_call(native.body, "expired")?, 0, 2)?;
        let after = native.occurrence(callback_expiry_call(branch, "expired")?, 1, 2)?;
        let budget_call = budget.site(callback_expiry_call(budget.body, "is_expired")?)?;
        let prefixes = [
            (before, vec![CallbackFrame::Main(Frame::Native)]),
            (
                budget_call,
                vec![
                    CallbackFrame::Main(Frame::Native),
                    CallbackFrame::Main(Frame::Budget),
                ],
            ),
            (after, vec![CallbackFrame::Main(Frame::Native)]),
        ];
        Ok(prefixes
            .into_iter()
            .map(|(site, mut active)| {
                // The source proves invocations/forwarding, not the caller's body.
                active.push(CallbackFrame::RequiredCallerExpiry {
                    invocation: site.clone(),
                    body: None,
                    bytes: None,
                });
                active.push(CallbackFrame::WholeOperation(callback_slot(
                    site.clone(),
                    "expiry_clock",
                    "H_i caller-bound expiry/clock whole operation",
                )));
                CallbackPath {
                    site,
                    active,
                    nested: Vec::new(),
                    cleanup: None,
                }
            })
            .collect())
    }

    fn projected_callback_adapter(
        path: &CallbackPath,
    ) -> Result<CallbackSite, CallbackStackRefusal> {
        let mut slots = path.active.iter().filter_map(|frame| {
            if let CallbackFrame::WholeOperation(slot) = frame
                && slot.phase == "callback_adapter"
            {
                Some(&slot.site)
            } else {
                None
            }
        });
        let site = slots.next().ok_or(CallbackStackRefusal::NotDerived)?;
        if slots.next().is_some() {
            return Err(CallbackStackRefusal::NotDerived);
        }
        Ok(site.clone())
    }

    fn project_callback_order(
        paths: &[CallbackPath],
        measure: &CallbackSite,
        evaluation: &CallbackSite,
        dispatch: &CallbackSite,
        invocation: &CallbackSite,
    ) -> Result<Vec<(CallbackSite, CallbackSite)>, CallbackStackRefusal> {
        let [
            input,
            bytes,
            units,
            projected,
            _,
            unavailable,
            error,
            _,
            before,
            budget_expiry,
            after,
            argument,
        ] = paths
        else {
            return Err(CallbackStackRefusal::NotDerived);
        };
        let [nodes, sum] = bytes.nested.as_slice() else {
            return Err(CallbackStackRefusal::NotDerived);
        };
        Ok(vec![
            (measure.clone(), projected_callback_adapter(input)?),
            (argument.site.clone(), projected_callback_adapter(bytes)?),
            (
                projected_callback_adapter(bytes)?,
                projected_callback_adapter(units)?,
            ),
            (
                projected_callback_adapter(units)?,
                projected_callback_adapter(projected)?,
            ),
            (projected_callback_adapter(projected)?, evaluation.clone()),
            (evaluation.clone(), projected_callback_adapter(error)?),
            (dispatch.clone(), projected_callback_adapter(unavailable)?),
            (budget_expiry.site.clone(), invocation.clone()),
            (before.site.clone(), measure.clone()),
            (evaluation.clone(), after.site.clone()),
            (nodes.site.clone(), sum.site.clone()),
        ])
    }

    fn project_callback_failures(
        paths: &[CallbackPath],
        evaluation: &CallbackSite,
        invocation: &CallbackSite,
    ) -> Result<Vec<(CallbackSite, Vec<CallbackSite>)>, CallbackStackRefusal> {
        let [
            input,
            bytes,
            _,
            _,
            _,
            _,
            error,
            budget_error,
            _,
            _,
            after,
            _,
        ] = paths
        else {
            return Err(CallbackStackRefusal::NotDerived);
        };
        let [nodes, sum] = bytes.nested.as_slice() else {
            return Err(CallbackStackRefusal::NotDerived);
        };
        Ok(vec![
            (input.site.clone(), vec![evaluation.clone()]),
            (error.site.clone(), vec![after.site.clone()]),
            (budget_error.site.clone(), vec![invocation.clone()]),
            (nodes.site.clone(), vec![sum.site.clone()]),
        ])
    }

    fn derive_callback_stack(
        definitions: &[(SourceRole, syn::Item)],
    ) -> Result<CallbackStackContract, CallbackStackRefusal> {
        // The existing closed profiles own source/type/call applicability.
        // No literal oracle, whole-context function count or hash supplies it.
        derive(definitions).map_err(|_error| CallbackStackRefusal::SourceProfile)?;
        let native = work::stack_function(
            definitions,
            SourceRole::Native,
            None,
            "validate_native_parameters",
        )
        .map_err(|_error| CallbackStackRefusal::SourceProfile)?;
        let budget = work::stack_function(
            definitions,
            SourceRole::Budget,
            Some("SchemaWorkBudget"),
            "evaluate",
        )
        .map_err(|_error| CallbackStackRefusal::SourceProfile)?;
        let native_source = CallbackSource::new(Function::Native, native.body());
        let budget_source = CallbackSource::new(Function::Budget, budget.body());
        let branch = callback_native_branch(native_source.body)?;
        let (input, measure) = project_input_error_callback(&native_source, branch)?;
        let (cost, argument) = project_cost_callbacks(&native_source, branch)?;
        let ValidationCallbackPaths {
            paths: validation,
            evaluation,
            dispatch,
            forwarded,
        } = project_validation_callbacks(&native_source, branch)?;
        let (budget_error, invocation) = project_budget_error_callback(&budget_source)?;
        let mut paths = vec![input];
        paths.extend(cost);
        paths.extend(validation);
        paths.push(budget_error);
        paths.extend(project_expiry_paths(
            &native_source,
            &budget_source,
            branch,
        )?);
        paths.push(argument);
        let before = project_callback_order(&paths, &measure, &evaluation, &dispatch, &invocation)?;
        let failure_skips = project_callback_failures(&paths, &evaluation, &invocation)?;
        let [_, _, _, _, validation_body, _, _, _, _, budget_expiry, _, _] = paths.as_slice()
        else {
            return Err(CallbackStackRefusal::NotDerived);
        };
        let bindings = vec![
            (validation_body.site.clone(), invocation),
            (forwarded, budget_expiry.site.clone()),
        ];
        let own_calls = vec![(dispatch, validation_body.active.clone())];
        paths.extend(project_direct_dependencies(
            &native_source,
            &budget_source,
            branch,
        )?);
        Ok(CallbackStackContract {
            paths,
            before,
            bindings,
            own_calls,
            failure_skips,
        })
    }

    fn project_direct_dependencies(
        native: &CallbackSource<'_>,
        budget: &CallbackSource<'_>,
        branch: &syn::Block,
    ) -> Result<Vec<CallbackPath>, CallbackStackRefusal> {
        let native_calls = original_calls("validate_native_parameters", native.body);
        let mut reads = native_calls
            .iter()
            .filter(|call| call.callee == "get" && call.receiver.as_deref() == Some("INITIALIZED"));
        let read = reads.next().ok_or(CallbackStackRefusal::SourceProfile)?;
        if reads.next().is_some() {
            return Err(CallbackStackRefusal::SourceProfile);
        }
        let readiness = CallbackSite {
            function: Function::Native,
            expression: read.expression.clone(),
            occurrence: 0,
        };
        let overflow = callback_method(callback_local(branch, "cost")?)?;
        let remaining = callback_method(callback_local(budget.body, "remaining")?)?;
        let subtract = callback_method(remaining.receiver.as_ref())?;
        let rows = [
            (readiness, vec![Frame::Native], "OnceLock::get"),
            (native.site(overflow)?, vec![Frame::Native], "Option::ok_or"),
            (
                budget.site(subtract)?,
                vec![Frame::Native, Frame::Budget],
                "u64::checked_sub",
            ),
            (
                budget.site(remaining)?,
                vec![Frame::Native, Frame::Budget],
                "Option::ok_or",
            ),
        ];
        Ok(rows
            .into_iter()
            .map(|(site, frames, operation)| {
                let mut active = frames
                    .into_iter()
                    .map(CallbackFrame::Main)
                    .collect::<Vec<_>>();
                active.push(CallbackFrame::WholeOperation(callback_slot(
                    site.clone(),
                    "direct_dependency",
                    operation,
                )));
                CallbackPath {
                    site,
                    active,
                    nested: Vec::new(),
                    cleanup: None,
                }
            })
            .collect())
    }

    impl CallbackSite {
        pub(in crate::schema_validation) fn source_function(&self) -> (SourceRole, &'static str) {
            match self.function {
                Function::Native => (SourceRole::Native, "validate_native_parameters"),
                Function::Budget => (SourceRole::Budget, "SchemaWorkBudget::evaluate"),
            }
        }
        pub(in crate::schema_validation) fn expression(&self) -> &str {
            &self.expression
        }
        pub(in crate::schema_validation) fn occurrence(&self) -> usize {
            self.occurrence
        }
    }

    impl CallbackExit {
        pub(in crate::schema_validation) fn as_str(self) -> &'static str {
            match self {
                Self::Normal => "normal",
                Self::ReturnedError => "returned_error",
                Self::Unwind => "unwind",
            }
        }
    }

    impl CallbackSlot {
        pub(in crate::schema_validation) fn site(&self) -> &CallbackSite {
            &self.site
        }
        pub(in crate::schema_validation) fn phase(&self) -> &'static str {
            self.phase
        }
        pub(in crate::schema_validation) fn operation(&self) -> &'static str {
            self.operation
        }
        pub(in crate::schema_validation) fn exits(&self) -> &[CallbackExit; 3] {
            &self.exits
        }
        pub(in crate::schema_validation) fn target_bytes(&self) -> Option<u64> {
            self.bytes.map(|frame_bytes| frame_bytes.0)
        }
        pub(in crate::schema_validation) fn target_binding(&self) -> Option<&str> {
            self.target_binding.as_deref()
        }
        // A required existing service fact, never a concrete caller-body join.
        pub(in crate::schema_validation) fn clock_requirement(&self) -> Option<TargetRequirement> {
            (self.phase == "expiry_clock")
                .then_some(TargetRequirement::Unavailable(TargetFact::ClockService))
        }
    }

    impl CallbackFrame {
        pub(in crate::schema_validation) fn kind(&self) -> &'static str {
            match self {
                Self::Main(_) => "main",
                Self::Own { .. } => "own_callback",
                Self::WholeOperation(_) => "whole_operation",
                Self::RequiredCallerExpiry { .. } => "required_caller_expiry",
            }
        }
        pub(in crate::schema_validation) fn site(&self) -> Option<&CallbackSite> {
            match self {
                Self::Main(_) => None,
                Self::Own { site, .. } => Some(site),
                Self::WholeOperation(slot) => Some(&slot.site),
                Self::RequiredCallerExpiry { invocation, .. } => Some(invocation),
            }
        }
        pub(in crate::schema_validation) fn source_function(&self) -> (SourceRole, &'static str) {
            match self {
                Self::Main(Frame::Native | Frame::ValidationCallback) => {
                    (SourceRole::Native, "validate_native_parameters")
                }
                Self::Main(Frame::Budget) => (SourceRole::Budget, "SchemaWorkBudget::evaluate"),
                Self::Main(Frame::MeasureInput) => (SourceRole::Input, "measure_schema_input"),
                Self::Own { site, .. }
                | Self::RequiredCallerExpiry {
                    invocation: site, ..
                } => site.source_function(),
                Self::WholeOperation(slot) => slot.site.source_function(),
            }
        }
        pub(in crate::schema_validation) fn alias(&self) -> Option<&'static str> {
            match self {
                Self::Own { alias, .. } => alias.map(frame_name),
                Self::Main(_) | Self::WholeOperation(_) | Self::RequiredCallerExpiry { .. } => None,
            }
        }
        pub(in crate::schema_validation) fn dependency(&self) -> Option<&CallbackSlot> {
            match self {
                Self::WholeOperation(slot) => Some(slot),
                Self::Main(_) | Self::Own { .. } | Self::RequiredCallerExpiry { .. } => None,
            }
        }
        pub(in crate::schema_validation) fn required_caller_body(&self) -> Option<&CallbackSite> {
            match self {
                Self::RequiredCallerExpiry { body, .. } => body.as_ref(),
                Self::Main(_) | Self::Own { .. } | Self::WholeOperation(_) => None,
            }
        }
        pub(in crate::schema_validation) fn target_bytes(&self) -> Option<u64> {
            match self {
                Self::Main(_) => None,
                Self::Own { bytes, .. } | Self::RequiredCallerExpiry { bytes, .. } => {
                    bytes.map(|frame_bytes| frame_bytes.0)
                }
                Self::WholeOperation(slot) => slot.target_bytes(),
            }
        }
    }

    impl CallbackPath {
        pub(in crate::schema_validation) fn site(&self) -> &CallbackSite {
            &self.site
        }
        pub(in crate::schema_validation) fn active(&self) -> &[CallbackFrame] {
            &self.active
        }
        pub(in crate::schema_validation) fn nested(&self) -> &[CallbackSlot] {
            &self.nested
        }
        pub(in crate::schema_validation) fn cleanup(&self) -> Option<&CallbackSlot> {
            self.cleanup.as_ref()
        }
    }

    impl CallbackStackContract {
        pub(in crate::schema_validation) fn paths(&self) -> &[CallbackPath] {
            &self.paths
        }
        pub(in crate::schema_validation) fn before(&self) -> &[(CallbackSite, CallbackSite)] {
            &self.before
        }
        pub(in crate::schema_validation) fn bindings(&self) -> &[(CallbackSite, CallbackSite)] {
            &self.bindings
        }
        pub(in crate::schema_validation) fn own_calls(
            &self,
        ) -> &[(CallbackSite, Vec<CallbackFrame>)] {
            &self.own_calls
        }
        pub(in crate::schema_validation) fn failure_skips(
            &self,
        ) -> &[(CallbackSite, Vec<CallbackSite>)] {
            &self.failure_skips
        }
    }

    fn callback_stack_data(
        definitions: &[(SourceRole, syn::Item)],
    ) -> super::CoordinatorCallbackStackData {
        super::CoordinatorCallbackStackData {
            result: derive_callback_stack(definitions),
        }
    }

    fn callback_site(function: Function, expression: impl quote::ToTokens) -> CallbackSite {
        let syntax = syn::parse2::<syn::Expr>(expression.to_token_stream())
            .expect("literal callback fixture is an expression");
        CallbackSite {
            function,
            expression: tokens(&syntax),
            occurrence: 0,
        }
    }

    fn callback_slot(
        site: CallbackSite,
        phase: &'static str,
        operation: &'static str,
    ) -> CallbackSlot {
        CallbackSlot {
            site,
            phase,
            operation,
            exits: [
                CallbackExit::Normal,
                CallbackExit::ReturnedError,
                CallbackExit::Unwind,
            ],
            bytes: None,
            target_binding: None,
        }
    }

    fn expected_callback_path(
        site: CallbackSite,
        mut active: Vec<CallbackFrame>,
        adapter: Option<CallbackSlot>,
        nested: Vec<CallbackSlot>,
        alias: Option<Frame>,
    ) -> CallbackPath {
        if let Some(slot) = adapter {
            active.push(CallbackFrame::WholeOperation(slot));
        }
        active.push(CallbackFrame::Own {
            site: site.clone(),
            alias,
            bytes: None,
        });
        let cleanup = Some(callback_slot(
            site.clone(),
            "callback_cleanup",
            "coordinator callback local/error cleanup whole operation",
        ));
        CallbackPath {
            site,
            active,
            nested,
            cleanup,
        }
    }

    fn callback_main(frames: &[Frame]) -> Vec<CallbackFrame> {
        frames.iter().copied().map(CallbackFrame::Main).collect()
    }

    fn expected_measure_call() -> CallbackSite {
        callback_site(
            Function::Native,
            quote::quote!(measure_schema_input(
                value,
                SchemaInputLimits {
                    serialized_bytes: 0x0001_0000,
                    nodes: 4_096,
                    depth: 32,
                },
            )),
        )
    }

    fn expected_budget_call() -> CallbackSite {
        callback_site(
            Function::Native,
            quote::quote!(budget.evaluate(cost, &mut expired, || {
                super::staging::validate_native(owner, value).unwrap_or_else(|| {
                    available = false;
                    false
                })
            })),
        )
    }

    fn expected_dispatch_call() -> CallbackSite {
        callback_site(
            Function::Native,
            quote::quote!(super::staging::validate_native(owner, value)),
        )
    }

    fn native_input_error_path() -> CallbackPath {
        let body = quote::quote!(|_error| NativeSchemaError::InvalidParameters);
        expected_callback_path(
            callback_site(Function::Native, &body),
            callback_main(&[Frame::Native]),
            Some(callback_slot(
                callback_site(
                    Function::Native,
                    quote::quote!(measure_schema_input(value, SchemaInputLimits { serialized_bytes: 0x0001_0000, nodes: 4_096, depth: 32, },).map_err(#body)),
                ),
                "callback_adapter",
                "Result::map_err",
            )),
            vec![],
            None,
        )
    }

    fn native_cost_bytes_path() -> CallbackPath {
        let body = quote::quote!(|bytes| {
            let nodes = stats.nodes.checked_mul(128)?;
            bytes.checked_add(nodes)
        });
        expected_callback_path(
            callback_site(Function::Native, &body),
            callback_main(&[Frame::Native]),
            Some(callback_slot(
                callback_site(
                    Function::Native,
                    quote::quote!(stats.serialized_bytes.checked_mul(16).and_then(#body)),
                ),
                "callback_adapter",
                "Option::and_then",
            )),
            vec![
                callback_slot(
                    callback_site(
                        Function::Native,
                        quote::quote!(stats.nodes.checked_mul(128)),
                    ),
                    "callback_nested",
                    "u64::checked_mul",
                ),
                callback_slot(
                    callback_site(Function::Native, quote::quote!(bytes.checked_add(nodes))),
                    "callback_nested",
                    "u64::checked_add",
                ),
            ],
            None,
        )
    }

    fn native_cost_units_path() -> CallbackPath {
        let body = quote::quote!(|units| units.checked_add(1_024));
        expected_callback_path(
            callback_site(Function::Native, &body),
            callback_main(&[Frame::Native]),
            Some(callback_slot(
                callback_site(
                    Function::Native,
                    quote::quote!(stats.serialized_bytes.checked_mul(16).and_then(|bytes| { let nodes = stats.nodes.checked_mul(128)?; bytes.checked_add(nodes) }).and_then(#body)),
                ),
                "callback_adapter",
                "Option::and_then",
            )),
            vec![callback_slot(
                callback_site(Function::Native, quote::quote!(units.checked_add(1_024))),
                "callback_nested",
                "u64::checked_add",
            )],
            None,
        )
    }

    fn native_projected_cost_path() -> CallbackPath {
        let body = quote::quote!(|work_units| SchemaEvaluationCost {
            work_units,
            scratch_bytes: NATIVE_SCHEMA_SCRATCH_BYTES,
        });
        expected_callback_path(
            callback_site(Function::Native, &body),
            callback_main(&[Frame::Native]),
            Some(callback_slot(
                callback_site(Function::Native, quote::quote!(work.map(#body))),
                "callback_adapter",
                "Option::map",
            )),
            vec![],
            None,
        )
    }

    fn native_validation_path() -> CallbackPath {
        let body = quote::quote!(|| {
            super::staging::validate_native(owner, value).unwrap_or_else(|| {
                available = false;
                false
            })
        });
        expected_callback_path(
            callback_site(Function::Native, &body),
            callback_main(&[Frame::Native, Frame::Budget]),
            None,
            vec![],
            Some(Frame::ValidationCallback),
        )
    }

    fn native_unavailable_path() -> CallbackPath {
        let body = quote::quote!(|| {
            available = false;
            false
        });
        expected_callback_path(
            callback_site(Function::Native, &body),
            native_validation_path().active,
            Some(callback_slot(
                callback_site(
                    Function::Native,
                    quote::quote!(super::staging::validate_native(owner, value).unwrap_or_else(#body)),
                ),
                "callback_adapter",
                "Option::unwrap_or_else",
            )),
            vec![],
            None,
        )
    }

    fn native_budget_error_path() -> CallbackPath {
        let body = quote::quote!(|error| match error {
            SchemaEvaluationError::Deadline => NativeSchemaError::Deadline,
            SchemaEvaluationError::CostOverflow
            | SchemaEvaluationError::ZeroWork
            | SchemaEvaluationError::SingleWork
            | SchemaEvaluationError::Scratch
            | SchemaEvaluationError::AggregateWork => NativeSchemaError::Resource,
        });
        expected_callback_path(
            callback_site(Function::Native, &body),
            callback_main(&[Frame::Native]),
            Some(callback_slot(
                callback_site(
                    Function::Native,
                    quote::quote!(budget.evaluate(cost, &mut expired, || { super::staging::validate_native(owner, value).unwrap_or_else(|| { available = false; false }) }).map_err(#body)),
                ),
                "callback_adapter",
                "Result::map_err",
            )),
            vec![],
            None,
        )
    }

    fn budget_cost_error_path() -> CallbackPath {
        let body = quote::quote!(|SchemaCostError::Overflow| SchemaEvaluationError::CostOverflow);
        expected_callback_path(
            callback_site(Function::Budget, &body),
            callback_main(&[Frame::Native, Frame::Budget]),
            Some(callback_slot(
                callback_site(
                    Function::Budget,
                    quote::quote!(projected_cost.map_err(#body)),
                ),
                "callback_adapter",
                "Result::map_err",
            )),
            vec![],
            None,
        )
    }

    fn expected_expiry_paths() -> Vec<CallbackPath> {
        let before = callback_site(Function::Native, quote::quote!(expired()));
        let budget = callback_site(Function::Budget, quote::quote!(is_expired()));
        let mut after = before.clone();
        after.occurrence = 1;
        [
            (before, callback_main(&[Frame::Native])),
            (budget, callback_main(&[Frame::Native, Frame::Budget])),
            (after, callback_main(&[Frame::Native])),
        ]
        .into_iter()
        .map(|(site, mut active)| {
            active.push(CallbackFrame::RequiredCallerExpiry {
                invocation: site.clone(),
                body: None,
                bytes: None,
            });
            active.push(CallbackFrame::WholeOperation(callback_slot(
                site.clone(),
                "expiry_clock",
                "H_i caller-bound expiry/clock whole operation",
            )));
            CallbackPath {
                site,
                active,
                nested: Vec::new(),
                cleanup: None,
            }
        })
        .collect()
    }

    fn expected_argument_path() -> CallbackPath {
        let site = callback_site(
            Function::Native,
            quote::quote!(stats.serialized_bytes.checked_mul(16)),
        );
        let mut active = callback_main(&[Frame::Native]);
        active.push(CallbackFrame::WholeOperation(callback_slot(
            site.clone(),
            "call_argument",
            "u64::checked_mul",
        )));
        CallbackPath {
            site,
            active,
            nested: Vec::new(),
            cleanup: None,
        }
    }

    fn callback_adapter(path: &CallbackPath) -> CallbackSite {
        path.active
            .iter()
            .find_map(|frame| {
                if let CallbackFrame::WholeOperation(slot) = frame
                    && slot.phase == "callback_adapter"
                {
                    Some(slot.site.clone())
                } else {
                    None
                }
            })
            .unwrap()
    }

    fn expected_callback_before(paths: &[CallbackPath]) -> Vec<(CallbackSite, CallbackSite)> {
        assert_eq!(paths.len(), 12);
        assert_eq!(paths[1].nested.len(), 2);
        vec![
            (expected_measure_call(), callback_adapter(&paths[0])),
            (paths[11].site.clone(), callback_adapter(&paths[1])),
            (callback_adapter(&paths[1]), callback_adapter(&paths[2])),
            (callback_adapter(&paths[2]), callback_adapter(&paths[3])),
            (callback_adapter(&paths[3]), expected_budget_call()),
            (expected_budget_call(), callback_adapter(&paths[6])),
            (expected_dispatch_call(), callback_adapter(&paths[5])),
            (
                paths[9].site.clone(),
                callback_site(Function::Budget, quote::quote!(validate())),
            ),
            (paths[8].site.clone(), expected_measure_call()),
            (expected_budget_call(), paths[10].site.clone()),
            (
                paths[1].nested[0].site.clone(),
                paths[1].nested[1].site.clone(),
            ),
        ]
    }

    fn expected_callback_stack() -> CallbackStackContract {
        let mut paths = vec![
            native_input_error_path(),
            native_cost_bytes_path(),
            native_cost_units_path(),
            native_projected_cost_path(),
            native_validation_path(),
            native_unavailable_path(),
            native_budget_error_path(),
            budget_cost_error_path(),
        ];
        paths.extend(expected_expiry_paths());
        paths.push(expected_argument_path());
        let before = expected_callback_before(&paths);
        let bindings = vec![
            (
                paths[4].site.clone(),
                callback_site(Function::Budget, quote::quote!(validate())),
            ),
            (
                callback_site(Function::Native, quote::quote!(&mut expired)),
                paths[9].site.clone(),
            ),
        ];
        let own_calls = vec![(expected_dispatch_call(), paths[4].active.clone())];
        let failure_skips = vec![
            (paths[0].site.clone(), vec![expected_budget_call()]),
            (paths[6].site.clone(), vec![paths[10].site.clone()]),
            (
                paths[7].site.clone(),
                vec![callback_site(Function::Budget, quote::quote!(validate()))],
            ),
            (
                paths[1].nested[0].site.clone(),
                vec![paths[1].nested[1].site.clone()],
            ),
        ];
        for (function, expression, operation, frames) in [
            (
                Function::Native,
                quote::quote!(INITIALIZED.get()),
                "OnceLock::get",
                vec![Frame::Native],
            ),
            (
                Function::Native,
                quote::quote!(
                    work.map(|work_units| SchemaEvaluationCost {
                        work_units,
                        scratch_bytes: NATIVE_SCHEMA_SCRATCH_BYTES,
                    })
                    .ok_or(SchemaCostError::Overflow)
                ),
                "Option::ok_or",
                vec![Frame::Native],
            ),
            (
                Function::Budget,
                quote::quote!(self.remaining.checked_sub(cost.work_units)),
                "u64::checked_sub",
                vec![Frame::Native, Frame::Budget],
            ),
            (
                Function::Budget,
                quote::quote!(
                    self.remaining
                        .checked_sub(cost.work_units)
                        .ok_or(SchemaEvaluationError::AggregateWork)
                ),
                "Option::ok_or",
                vec![Frame::Native, Frame::Budget],
            ),
        ] {
            let site = callback_site(function, expression);
            let mut active = callback_main(&frames);
            active.push(CallbackFrame::WholeOperation(callback_slot(
                site.clone(),
                "direct_dependency",
                operation,
            )));
            paths.push(CallbackPath {
                site,
                active,
                nested: Vec::new(),
                cleanup: None,
            });
        }
        CallbackStackContract {
            paths,
            before,
            bindings,
            own_calls,
            failure_skips,
        }
    }

    fn assert_callback_literal_paths(expected: &CallbackStackContract) {
        assert_eq!(expected.paths.len(), 16);
        assert_eq!(expected.before.len(), 11);
        assert_eq!(expected.bindings.len(), 2);
        assert_eq!(expected.own_calls.len(), 1);
        assert_eq!(expected.failure_skips.len(), 4);
        let callbacks = &expected.paths[..8];
        assert_eq!(
            callbacks
                .iter()
                .filter(|path| path.site.function == Function::Native)
                .count(),
            7
        );
        assert_eq!(
            callbacks
                .iter()
                .filter(|path| path.site.function == Function::Budget)
                .count(),
            1
        );
        let validation = &expected.paths[4].active;
        assert!(validation.iter().any(|frame| matches!(
            frame,
            CallbackFrame::Own {
                alias: Some(Frame::ValidationCallback),
                ..
            }
        )));
        assert!(
            !expected.paths[0]
                .active
                .contains(&CallbackFrame::Main(Frame::MeasureInput))
        );
        assert!(
            !expected.paths[6]
                .active
                .contains(&CallbackFrame::Main(Frame::Budget))
        );
        assert!(
            !expected.paths[7]
                .active
                .contains(&CallbackFrame::Main(Frame::ValidationCallback))
        );
        for path in &expected.paths[8..11] {
            assert!(!path.active.iter().any(|frame| matches!(
                frame,
                CallbackFrame::Own {
                    alias: Some(Frame::ValidationCallback),
                    ..
                }
            )));
        }
        assert_eq!(expected.paths[1].nested.len(), 2);
        assert_eq!(expected.paths[2].nested.len(), 1);
        for path in &expected.paths {
            assert_callback_unknown_targets(path);
        }
    }

    fn assert_callback_unknown_targets(path: &CallbackPath) {
        let mut slots = path
            .nested
            .iter()
            .chain(path.cleanup.iter())
            .collect::<Vec<_>>();
        for frame in &path.active {
            match frame {
                CallbackFrame::Main(_) => {}
                CallbackFrame::Own { bytes, .. } => assert_eq!(*bytes, None),
                CallbackFrame::RequiredCallerExpiry { body, bytes, .. } => {
                    assert_eq!(*bytes, None);
                    assert_eq!(*body, None, "concrete expiry body remains caller-owned");
                }
                CallbackFrame::WholeOperation(slot) => slots.push(slot),
            }
        }
        for slot in slots {
            assert_eq!(slot.bytes, None);
            assert_eq!(slot.target_binding, None);
            assert_eq!(
                slot.exits,
                [
                    CallbackExit::Normal,
                    CallbackExit::ReturnedError,
                    CallbackExit::Unwind,
                ]
            );
            assert!(!slot.site.expression.is_empty());
            assert!(!slot.phase.is_empty());
            assert!(!slot.operation.is_empty());
        }
    }

    fn callback_drift_specs(expected: &CallbackStackContract) -> Vec<(CallbackSite, syn::Expr)> {
        let replacements: [syn::Expr; 8] = [
            syn::parse_quote!(|_error| NativeSchemaError::Unavailable),
            syn::parse_quote!(|bytes| {
                let nodes = stats.nodes.checked_mul(127)?;
                bytes.checked_add(nodes)
            }),
            syn::parse_quote!(|units| units.checked_add(1_025)),
            syn::parse_quote!(|work_units| SchemaEvaluationCost {
                work_units,
                scratch_bytes: 0,
            }),
            syn::parse_quote!(|| {
                super::staging::validate_native(owner, value).unwrap_or_else(|| {
                    available = true;
                    false
                })
            }),
            syn::parse_quote!(|| {
                available = false;
                true
            }),
            syn::parse_quote!(|_error| NativeSchemaError::Resource),
            syn::parse_quote!(|SchemaCostError::Overflow| SchemaEvaluationError::Deadline),
        ];
        let mut controls = expected.paths[..8]
            .iter()
            .zip(replacements)
            .map(|(path, changed)| (path.site.clone(), changed))
            .collect::<Vec<_>>();
        controls.extend(
            expected.paths[8..11]
                .iter()
                .map(|path| (path.site.clone(), syn::parse_quote!(other_expired()))),
        );
        controls
    }

    struct CallbackExpressionDrift {
        original: String,
        replacement: syn::Expr,
        occurrence: usize,
        seen: usize,
        edits: usize,
    }

    impl VisitMut for CallbackExpressionDrift {
        fn visit_expr_mut(&mut self, i: &mut syn::Expr) {
            if tokens(i) == self.original {
                let occurrence = self.seen;
                self.seen = self.seen.checked_add(1).unwrap();
                if occurrence == self.occurrence {
                    *i = self.replacement.clone();
                    self.edits = self.edits.checked_add(1).unwrap();
                    return;
                }
            }
            visit_mut::visit_expr_mut(self, i);
        }
    }

    fn callback_body_mut(
        definitions: &mut [(SourceRole, syn::Item)],
        index: usize,
        member: Option<usize>,
    ) -> &mut syn::Block {
        if let Some(method_index) = member {
            let syn::Item::Impl(implementation) = &mut definitions[index].1 else {
                panic!("original budget implementation");
            };
            let syn::ImplItem::Fn(method) = &mut implementation.items[method_index] else {
                panic!("original budget evaluate method");
            };
            &mut method.block
        } else {
            let syn::Item::Fn(function) = &mut definitions[index].1 else {
                panic!("original native function");
            };
            &mut function.block
        }
    }

    fn rehashed_callback_drift(
        definitions: &[(SourceRole, syn::Item)],
        site: &CallbackSite,
        replacement: syn::Expr,
    ) -> Vec<(SourceRole, syn::Item)> {
        use sha2::{Digest as _, Sha256};
        use syn::visit_mut::VisitMut as _;

        let (index, member) = location(definitions, site.function);
        let original = tokens(&definitions[index].1);
        let original_hash = hex::encode(Sha256::digest(original.as_bytes()));
        let mut changed = definitions.to_vec();
        let mut drift = CallbackExpressionDrift {
            original: site.expression.clone(),
            replacement,
            occurrence: site.occurrence,
            seen: 0,
            edits: 0,
        };
        drift.visit_block_mut(callback_body_mut(&mut changed, index, member));
        assert_eq!(drift.edits, 1, "one exact original expression: {site:?}");
        let changed_source = tokens(&changed[index].1);
        let changed_hash = hex::encode(Sha256::digest(changed_source.as_bytes()));
        assert_ne!(changed_source, original);
        assert_ne!(changed_hash, original_hash);
        // Reparsed, self-consistently rehashed syntax DATA is not a receipt.
        changed[index].1 = syn::parse_str(&changed_source).unwrap();
        assert_eq!(
            hex::encode(Sha256::digest(tokens(&changed[index].1).as_bytes())),
            changed_hash
        );
        changed
    }

    fn assert_callback_stack_current(
        definitions: &[(SourceRole, syn::Item)],
        normal: super::CoordinatorCallbackStackData,
    ) {
        let expected = expected_callback_stack();
        assert_callback_literal_paths(&expected);
        let actual = normal.result.as_ref().unwrap();
        for (function, expression, operation) in [
            (
                Function::Native,
                quote::quote!(INITIALIZED.get()),
                "OnceLock::get",
            ),
            (
                Function::Native,
                quote::quote!(
                    work.map(|work_units| SchemaEvaluationCost {
                        work_units,
                        scratch_bytes: NATIVE_SCHEMA_SCRATCH_BYTES,
                    })
                    .ok_or(SchemaCostError::Overflow)
                ),
                "Option::ok_or",
            ),
            (
                Function::Budget,
                quote::quote!(self.remaining.checked_sub(cost.work_units)),
                "u64::checked_sub",
            ),
            (
                Function::Budget,
                quote::quote!(
                    self.remaining
                        .checked_sub(cost.work_units)
                        .ok_or(SchemaEvaluationError::AggregateWork)
                ),
                "Option::ok_or",
            ),
        ] {
            let site = callback_site(function, expression);
            assert!(
                actual.paths.iter().any(|path| {
                    path.active
                        .iter()
                        .filter_map(CallbackFrame::dependency)
                        .chain(path.nested.iter())
                        .any(|slot| slot.site == site && slot.operation == operation)
                }),
                "native/budget dependency: {}",
                site.expression
            );
        }
        let controls = callback_drift_specs(&expected);
        assert_eq!(controls.len(), 11);
        let original = syntax(definitions);
        let mut outcomes = vec![("normal".to_owned(), normal.result)];
        let mut expected_outcomes = vec![("normal".to_owned(), Ok(expected.clone()))];
        for (index, (site, replacement)) in controls.into_iter().enumerate() {
            outcomes.push((
                format!("{index}:before"),
                derive_callback_stack(definitions),
            ));
            expected_outcomes.push((format!("{index}:before"), Ok(expected.clone())));
            let mut changed = rehashed_callback_drift(definitions, &site, replacement);
            assert_ne!(syntax(&changed), original);
            outcomes.push((format!("{index}:changed"), derive_callback_stack(&changed)));
            expected_outcomes.push((
                format!("{index}:changed"),
                Err(CallbackStackRefusal::SourceProfile),
            ));
            changed.clone_from(&definitions.to_vec());
            assert_eq!(syntax(&changed), original);
            outcomes.push((format!("{index}:restored"), derive_callback_stack(&changed)));
            expected_outcomes.push((format!("{index}:restored"), Ok(expected.clone())));
        }
        assert_eq!(
            outcomes.len(),
            34,
            "normal plus eleven before/changed/restored controls"
        );
        assert_eq!(
            outcomes, expected_outcomes,
            "own coordinator callback paths/slots are symbolic DATA, not whole StructuralStack"
        );
    }

    pub(super) fn assert_current(seed: &CapturedSeed, view: ValidationView<'_>) {
        let (definitions, normal, callbacks) =
            handoff::with_current_sources(seed, view, |inputs| {
                work::matched_context_definitions(inputs, seed, view).map(|definitions| {
                    let normal = derive(&definitions);
                    let callbacks = source_data(&definitions)
                        .unwrap()
                        .callback_stack_data()
                        .clone();
                    (definitions, normal, callbacks)
                })
            })
            .unwrap();
        // The existing source owner has closed before any result comparison.
        let controls = [
            (
                Edit::Missing(Function::Native),
                Refusal::MissingFunction(Function::Native),
            ),
            (
                Edit::Missing(Function::Budget),
                Refusal::MissingFunction(Function::Budget),
            ),
            (
                Edit::Duplicate(Function::Native),
                Refusal::DuplicateFunction(Function::Native),
            ),
            (
                Edit::Duplicate(Function::Budget),
                Refusal::DuplicateFunction(Function::Budget),
            ),
            (Edit::InputAfterEvaluate, Refusal::Order(Function::Native)),
            (
                Edit::ExpiryAfterValidation,
                Refusal::Order(Function::Budget),
            ),
            (
                Edit::NativeCallback,
                Refusal::CallbackDrift(Function::Native),
            ),
            (
                Edit::BudgetCallback,
                Refusal::CallbackDrift(Function::Budget),
            ),
        ];
        assert_eq!(controls.len(), 8);
        let original = syntax(&definitions);
        let mut outcomes = vec![("normal".to_owned(), normal)];
        let mut expected_outcomes = vec![("normal".to_owned(), Ok(expected()))];
        for (edit, refusal) in controls {
            outcomes.push((format!("{edit:?}:before"), derive(&definitions)));
            expected_outcomes.push((format!("{edit:?}:before"), Ok(expected())));
            let mut changed = definitions.clone();
            edit_definitions(&mut changed, edit);
            assert_ne!(syntax(&changed), original, "source before-state: {edit:?}");
            outcomes.push((format!("{edit:?}:changed"), derive(&changed)));
            expected_outcomes.push((format!("{edit:?}:changed"), Err(refusal)));
            changed.clone_from(&definitions);
            assert_eq!(syntax(&changed), original, "restored source: {edit:?}");
            outcomes.push((format!("{edit:?}:restored"), derive(&changed)));
            expected_outcomes.push((format!("{edit:?}:restored"), Ok(expected())));
        }
        assert_eq!(
            outcomes.len(),
            25,
            "normal plus eight before/changed/restored controls"
        );
        assert_eq!(
            outcomes, expected_outcomes,
            "native/budget conditional nesting must match the independent literal DATA; no common completion or helper/target fact follows"
        );
        assert_callback_stack_current(&definitions, callbacks);
    }
}

#[cfg(test)]
mod tests {
    use super::{
        ActivePath, CallEdge, CheckedBodies, CounterCallback, DutyKind, FrameBytes, FrameKey,
        FrameSlot, GeneratedStackData, InputCall, InputChild, InputCleanup, InputDependency,
        InputDepthCoefficient, InputDescent, InputExit, InputFrame, InputFunction, InputIteration,
        InputOwnCallback, InputRecurrence, InputRelease, InputSerialization, InputSite,
        InputStackContract, InputStackData, InputStackRefusal, InputStackSymbol, InputSymbolicPath,
        InputSymbolicTerm, InputTargetValue, InputVisitBound, OriginalCall, OwnerAnalysis,
        PartialCleanupPath, Refusal, SourceDependencyOperation, SourceDependencyPhase, StackDuty,
        StackShape, UnwindCleanupPath, check_sources, derive_input_stack, derive_shape,
        generated_stack_data, partial_cleanup_paths, unwind_cleanup_paths,
    };
    use super::{GeneratedReadinessRefusal, generated_cell_readiness_source};
    use crate::schema_build::application::CapturedSeed;
    use crate::schema_residency::{descriptor::ValidationView, with_current_descriptor};
    use crate::schema_validation::{
        handoff,
        operations::{
            self, BodyOperations, ExternalService, Primitive,
            model::{self, Exit, Kind, Op, Recipe, Site, Ty},
        },
        stack::{
            CallPath, DepthInputs, InputSymbolicFormula, InputSymbolicRefusal, LogicalFormula,
            Refusal as StackRefusal, SourceHelper, TargetIdentity, evaluate_hypothetical,
        },
        storage::{OwnerSchedule, owner_schedule_data},
        work::{self, SourceRole},
    };
    use quote::ToTokens as _;
    use serde_json::Value;
    use std::{
        collections::{BTreeMap, BTreeSet},
        slice,
    };

    fn input_site(function: InputFunction, expression: syn::Expr, occurrence: usize) -> InputSite {
        InputSite {
            function,
            expression: expression.into_token_stream().to_string(),
            occurrence,
        }
    }

    fn input_dependency(
        function: InputFunction,
        expression: syn::Expr,
        operation: &'static str,
    ) -> InputDependency {
        InputDependency {
            site: input_site(function, expression, 0),
            operation,
            bytes: None,
        }
    }

    fn input_call(
        owner: InputFunction,
        expression: syn::Expr,
        occurrence: usize,
        target: InputFunction,
        exit: InputExit,
    ) -> InputCall {
        InputCall {
            site: input_site(owner, expression, occurrence),
            target,
            exit,
            arguments: if target == InputFunction::CheckStringLen {
                vec![input_dependency(
                    owner,
                    syn::parse_quote!(text.len()),
                    "str::len",
                )]
            } else {
                Vec::new()
            },
        }
    }

    fn expected_input_calls() -> Vec<InputCall> {
        use InputExit::{PropagateError, TailReturn};
        use InputFunction::{
            ChargeBytes, ChargeString, CheckStringLen, EnterContainer, Measure, SerializedBytes,
            Visit,
        };
        let mut calls = vec![input_call(
            Measure,
            syn::parse_quote!(measurement.visit(value, 0)),
            0,
            Visit,
            PropagateError,
        )];
        calls.extend(expected_visit_calls());
        let helpers: [(InputFunction, syn::Expr, InputFunction, InputExit); 4] = [
            (
                EnterContainer,
                syn::parse_quote!(self.charge_bytes(2)),
                ChargeBytes,
                PropagateError,
            ),
            (
                ChargeString,
                syn::parse_quote!(self.check_string_len(text.len())),
                CheckStringLen,
                PropagateError,
            ),
            (
                ChargeString,
                syn::parse_quote!(serialized_json_bytes(text)),
                SerializedBytes,
                PropagateError,
            ),
            (
                ChargeString,
                syn::parse_quote!(self.charge_bytes(bytes)),
                ChargeBytes,
                TailReturn,
            ),
        ];
        calls.extend(
            helpers
                .into_iter()
                .map(|(owner, expression, target, exit)| {
                    input_call(owner, expression, 0, target, exit)
                }),
        );
        calls
    }

    fn expected_visit_calls() -> Vec<InputCall> {
        use InputExit::{PropagateError, TailReturn};
        use InputFunction::{
            ChargeBytes, ChargeNode, ChargeString, EnterContainer, SerializedBytes, Visit,
        };
        let rows: [(syn::Expr, usize, InputFunction, InputExit); 13] = [
            (
                syn::parse_quote!(self.charge_node()),
                0,
                ChargeNode,
                PropagateError,
            ),
            (
                syn::parse_quote!(self.enter_container(parent_depth)),
                0,
                EnterContainer,
                PropagateError,
            ),
            (
                syn::parse_quote!(self.charge_bytes(1)),
                0,
                ChargeBytes,
                PropagateError,
            ),
            (
                syn::parse_quote!(self.visit(item, depth)),
                0,
                Visit,
                PropagateError,
            ),
            (
                syn::parse_quote!(self.enter_container(parent_depth)),
                1,
                EnterContainer,
                PropagateError,
            ),
            (
                syn::parse_quote!(self.charge_bytes(1)),
                1,
                ChargeBytes,
                PropagateError,
            ),
            (
                syn::parse_quote!(self.charge_node()),
                1,
                ChargeNode,
                PropagateError,
            ),
            (
                syn::parse_quote!(self.charge_string(key)),
                0,
                ChargeString,
                PropagateError,
            ),
            (
                syn::parse_quote!(self.charge_bytes(1)),
                2,
                ChargeBytes,
                PropagateError,
            ),
            (
                syn::parse_quote!(self.visit(item, depth)),
                1,
                Visit,
                PropagateError,
            ),
            (
                syn::parse_quote!(self.charge_string(text)),
                0,
                ChargeString,
                TailReturn,
            ),
            (
                syn::parse_quote!(serialized_json_bytes(value)),
                0,
                SerializedBytes,
                PropagateError,
            ),
            (
                syn::parse_quote!(self.charge_bytes(bytes)),
                0,
                ChargeBytes,
                TailReturn,
            ),
        ];
        rows.into_iter()
            .map(|(expression, occurrence, target, exit)| {
                input_call(Visit, expression, occurrence, target, exit)
            })
            .collect()
    }

    fn expected_input_recurrence() -> InputRecurrence {
        use InputFunction::{EnterContainer, Measure, Visit};
        InputRecurrence {
            entry: input_site(Measure, syn::parse_quote!(measurement.visit(value, 0)), 0),
            descents: [InputChild::ArrayElement, InputChild::ObjectValueNotKey]
                .into_iter()
                .enumerate()
                .map(|(occurrence, child)| InputDescent {
                    call: input_site(
                        Visit,
                        syn::parse_quote!(self.visit(item, depth)),
                        occurrence,
                    ),
                    container_entry: input_site(
                        Visit,
                        syn::parse_quote!(self.enter_container(parent_depth)),
                        occurrence,
                    ),
                    child,
                })
                .collect(),
            increment: input_site(
                EnterContainer,
                syn::parse_quote!(parent_depth.checked_add(1)),
                0,
            ),
            rejection: input_site(
                EnterContainer,
                syn::parse_quote!(depth > self.limits.depth),
                0,
            ),
            returned_depth: input_site(EnterContainer, syn::parse_quote!(Ok(depth)), 0),
            bound: InputVisitBound::ContainerLimitPlusRoot,
            depth_zero_scalar: vec![Measure, Visit],
            depth_zero_rejected_container: vec![Measure, Visit, EnterContainer],
        }
    }

    fn expected_input_serialization() -> InputSerialization {
        use InputFunction::{
            ChargeString, CounterFlush, CounterWrite, Measure, SerializedBytes, Visit,
        };
        let slot = input_dependency(
            SerializedBytes,
            syn::parse_quote!(serde_json::to_writer(&mut counter, value)),
            "serde_json::to_writer (including provided Write protocol)",
        );
        InputSerialization {
            callbacks: [
                (CounterCallback::Write, CounterWrite),
                (CounterCallback::FlushProtocolOnly, CounterFlush),
            ]
            .into_iter()
            .map(|(kind, function)| {
                (
                    kind,
                    vec![
                        InputFrame::WholeOperation(slot.site.clone()),
                        InputFrame::Own(function),
                    ],
                )
            })
            .collect(),
            slot,
            callers: vec![
                vec![Measure, Visit, SerializedBytes],
                vec![Measure, Visit, ChargeString, SerializedBytes],
            ],
        }
    }

    fn expected_input_dependencies() -> Vec<InputDependency> {
        use InputFunction::{
            ChargeBytes, ChargeNode, CheckStringLen, CounterWrite, EnterContainer, SerializedBytes,
        };
        // Named requirements, NOT helper work prices or missing-target zeros.
        [
            (
                ChargeBytes,
                syn::parse_quote!(self.stats.serialized_bytes.checked_add(bytes)),
                "u64::checked_add / Option::ok_or",
            ),
            (
                ChargeNode,
                syn::parse_quote!(self.stats.nodes.checked_add(1)),
                "u64::checked_add / Option::ok_or",
            ),
            (
                CheckStringLen,
                syn::parse_quote!(u64::try_from(raw_len).ok()),
                "u64::try_from / Result::ok",
            ),
            (
                CheckStringLen,
                syn::parse_quote!(
                    u64::try_from(raw_len)
                        .ok()
                        .and_then(|length| length.checked_add(2))
                        .ok_or(SchemaInputError::Bytes)
                ),
                "Option::ok_or",
            ),
            (
                CheckStringLen,
                syn::parse_quote!(
                    self.limits
                        .serialized_bytes
                        .checked_sub(self.stats.serialized_bytes)
                ),
                "u64::checked_sub / Option::ok_or",
            ),
            (
                EnterContainer,
                syn::parse_quote!(parent_depth.checked_add(1)),
                "u32::checked_add / Option::ok_or",
            ),
            (
                EnterContainer,
                syn::parse_quote!(self.stats.max_depth.max(depth)),
                "u32::max",
            ),
            (
                SerializedBytes,
                syn::parse_quote!(Counter::default()),
                "Counter::default (fresh zero)",
            ),
            (CounterWrite, syn::parse_quote!(buf.len()), "slice::len"),
            (
                CounterWrite,
                syn::parse_quote!(u64::try_from(buf.len()).ok()),
                "u64::try_from / Result::ok",
            ),
        ]
        .into_iter()
        .map(|(owner, expression, operation)| input_dependency(owner, expression, operation))
        .chain([InputDependency {
            site: input_site(CounterWrite, syn::parse_quote!(buf.len()), 1),
            operation: "slice::len",
            bytes: None,
        }])
        .collect()
    }

    fn input_callback(
        owner: InputFunction,
        adapter_expression: syn::Expr,
        operation: &'static str,
        closure: syn::Expr,
        body: syn::Expr,
        nested_slots: Vec<InputDependency>,
    ) -> InputOwnCallback {
        let site = input_site(owner, closure, 0);
        let adapter = input_dependency(owner, adapter_expression, operation);
        InputOwnCallback {
            active_suffix: vec![
                InputFrame::Own(owner),
                InputFrame::WholeOperation(adapter.site.clone()),
                InputFrame::OwnCallback(site.clone()),
            ],
            site,
            bytes: None,
            body: input_site(owner, body, 0),
            adapter,
            nested_slots,
        }
    }

    fn expected_input_callbacks() -> Vec<InputOwnCallback> {
        use InputFunction::{CheckStringLen, CounterWrite};
        let mut callbacks = vec![
            input_callback(
                CheckStringLen,
                syn::parse_quote!(
                    u64::try_from(raw_len)
                        .ok()
                        .and_then(|length| length.checked_add(2))
                ),
                "Option::and_then",
                syn::parse_quote!(|length| length.checked_add(2)),
                syn::parse_quote!(length.checked_add(2)),
                vec![input_dependency(
                    CheckStringLen,
                    syn::parse_quote!(length.checked_add(2)),
                    "u64::checked_add",
                )],
            ),
            input_callback(
                CounterWrite,
                syn::parse_quote!(
                    u64::try_from(buf.len())
                        .ok()
                        .and_then(|len| self.0.checked_add(len))
                ),
                "Option::and_then",
                syn::parse_quote!(|len| self.0.checked_add(len)),
                syn::parse_quote!(self.0.checked_add(len)),
                vec![input_dependency(
                    CounterWrite,
                    syn::parse_quote!(self.0.checked_add(len)),
                    "u64::checked_add",
                )],
            ),
            input_callback(
                CounterWrite,
                syn::parse_quote!(
                    u64::try_from(buf.len())
                        .ok()
                        .and_then(|len| self.0.checked_add(len))
                        .ok_or_else(|| io::Error::other("JSON size overflow"))
                ),
                "Option::ok_or_else",
                syn::parse_quote!(|| io::Error::other("JSON size overflow")),
                syn::parse_quote!(io::Error::other("JSON size overflow")),
                vec![input_dependency(
                    CounterWrite,
                    syn::parse_quote!(io::Error::other("JSON size overflow")),
                    "io::Error::other",
                )],
            ),
        ];
        callbacks.extend(expected_input_error_callbacks());
        callbacks
    }

    fn expected_input_error_callbacks() -> Vec<InputOwnCallback> {
        use InputFunction::{ChargeString, Visit};
        let adapters: [(InputFunction, syn::Expr); 2] = [
            (
                ChargeString,
                syn::parse_quote!(
                    serialized_json_bytes(text)
                        .map_err(|_serialization| SchemaInputError::Representation)
                ),
            ),
            (
                Visit,
                syn::parse_quote!(
                    serialized_json_bytes(value)
                        .map_err(|_serialization| SchemaInputError::Representation)
                ),
            ),
        ];
        adapters
            .into_iter()
            .map(|(owner, adapter)| {
                input_callback(
                    owner,
                    adapter,
                    "Result::map_err",
                    syn::parse_quote!(|_serialization| SchemaInputError::Representation),
                    syn::parse_quote!(SchemaInputError::Representation),
                    vec![input_dependency(
                        owner,
                        syn::parse_quote!(|_serialization| SchemaInputError::Representation),
                        "serde_json::Error retirement at callback exit",
                    )],
                )
            })
            .collect()
    }

    fn expected_input_cleanup() -> Vec<InputCleanup> {
        use InputFunction::{ChargeString, Measure, SerializedBytes, Visit};
        let mut result = Vec::new();
        for (expression, release) in [
            (
                syn::parse_quote!(for item in items {
                    if !first {
                        self.charge_bytes(1)?;
                    }
                    first = false;
                    self.visit(item, depth)?;
                }),
                InputRelease::BorrowedArrayIterator,
            ),
            (
                syn::parse_quote!(for (key, item) in properties {
                    if !first {
                        self.charge_bytes(1)?;
                    }
                    first = false;
                    self.charge_node()?;
                    self.charge_string(key)?;
                    self.charge_bytes(1)?;
                    self.visit(item, depth)?;
                }),
                InputRelease::BorrowedObjectIterator,
            ),
        ] {
            result.push(InputCleanup {
                site: input_site(Visit, expression, 0),
                retained: vec![InputFrame::Own(Measure), InputFrame::Own(Visit)],
                release,
                exits: vec![
                    InputExit::Return,
                    InputExit::PropagateError,
                    InputExit::Unwind,
                ],
            });
        }
        result.push(InputCleanup {
            site: input_site(
                SerializedBytes,
                syn::parse_quote!(serde_json::to_writer(&mut counter, value)),
                0,
            ),
            retained: vec![InputFrame::Own(SerializedBytes)],
            release: InputRelease::CounterLocal,
            exits: vec![
                InputExit::Return,
                InputExit::PropagateError,
                InputExit::Unwind,
            ],
        });
        let error_paths: [(InputFunction, syn::Expr, Vec<InputFrame>); 2] = [
            (
                Visit,
                syn::parse_quote!(
                    serialized_json_bytes(value)
                        .map_err(|_serialization| SchemaInputError::Representation)
                ),
                vec![InputFrame::Own(Measure), InputFrame::Own(Visit)],
            ),
            (
                ChargeString,
                syn::parse_quote!(
                    serialized_json_bytes(text)
                        .map_err(|_serialization| SchemaInputError::Representation)
                ),
                vec![
                    InputFrame::Own(Measure),
                    InputFrame::Own(Visit),
                    InputFrame::Own(ChargeString),
                ],
            ),
        ];
        for (owner, operand, path_frames) in error_paths {
            let mut retained_frames = path_frames;
            retained_frames.push(InputFrame::WholeOperation(input_site(
                owner,
                operand.clone(),
                0,
            )));
            retained_frames.push(InputFrame::OwnCallback(input_site(
                owner,
                syn::parse_quote!(|_serialization| SchemaInputError::Representation),
                0,
            )));
            result.push(InputCleanup {
                site: input_site(owner, operand, 0),
                retained: retained_frames,
                release: InputRelease::MappedSerializationError,
                exits: vec![InputExit::PropagateError, InputExit::Unwind],
            });
        }
        result
    }

    fn expected_input_stack() -> InputStackContract {
        use InputFunction::{
            ChargeBytes, ChargeNode, ChargeString, CheckStringLen, CounterFlush, CounterWrite,
            EnterContainer, Measure, SerializedBytes, Visit,
        };
        InputStackContract {
            root: Measure,
            frames: [
                Measure,
                Visit,
                EnterContainer,
                ChargeNode,
                ChargeBytes,
                CheckStringLen,
                ChargeString,
                SerializedBytes,
                CounterWrite,
                CounterFlush,
            ]
            .into_iter()
            .map(|function| (function, None))
            .collect(),
            calls: expected_input_calls(),
            recurrence: expected_input_recurrence(),
            serialization: expected_input_serialization(),
            own_callbacks: expected_input_callbacks(),
            dependencies: expected_input_dependencies(),
            iterations: expected_input_iterations(),
            cleanup: expected_input_cleanup(),
        }
    }

    fn expected_input_iterations() -> Vec<InputIteration> {
        // Reuse only the literal loop anchors, never the actual deriver's output.
        expected_input_cleanup()
            .into_iter()
            .filter_map(|cleanup| {
                let (construction, next, retirement) = match cleanup.release {
                    InputRelease::BorrowedArrayIterator => (
                        "IntoIterator::into_iter(&[Value])",
                        "Iterator::next (borrowed array slice)",
                        "borrowed array iterator retirement",
                    ),
                    InputRelease::BorrowedObjectIterator => (
                        "IntoIterator::into_iter(&serde_json::Map)",
                        "Iterator::next (borrowed serde_json::Map entries)",
                        "borrowed object iterator retirement",
                    ),
                    InputRelease::CounterLocal | InputRelease::MappedSerializationError => {
                        return None;
                    }
                };
                let slot = |operation| InputDependency {
                    site: cleanup.site.clone(),
                    operation,
                    bytes: None,
                };
                Some(InputIteration {
                    construction: slot(construction),
                    next: slot(next),
                    retirement: slot(retirement),
                    site: cleanup.site,
                })
            })
            .collect()
    }

    #[derive(Clone, Copy)]
    enum InputDefinitionEdit {
        Missing,
        Duplicate,
        Drift,
        UnknownCall,
    }

    fn input_definition_identity(
        function: InputFunction,
    ) -> (SourceRole, Option<&'static str>, &'static str) {
        use InputFunction::{
            ChargeBytes, ChargeNode, ChargeString, CheckStringLen, CounterFlush, CounterWrite,
            EnterContainer, Measure, SerializedBytes, Visit,
        };
        match function {
            Measure => (SourceRole::Input, None, "measure_schema_input"),
            Visit => (SourceRole::Input, Some("InputMeasurement"), "visit"),
            EnterContainer => (
                SourceRole::Input,
                Some("InputMeasurement"),
                "enter_container",
            ),
            ChargeNode => (SourceRole::Input, Some("InputMeasurement"), "charge_node"),
            ChargeBytes => (SourceRole::Input, Some("InputMeasurement"), "charge_bytes"),
            CheckStringLen => (
                SourceRole::Input,
                Some("InputMeasurement"),
                "check_string_len",
            ),
            ChargeString => (SourceRole::Input, Some("InputMeasurement"), "charge_string"),
            SerializedBytes => (SourceRole::JsonSize, None, "serialized_json_bytes"),
            CounterWrite => (SourceRole::JsonSize, Some("Counter"), "write"),
            CounterFlush => (SourceRole::JsonSize, Some("Counter"), "flush"),
        }
    }

    fn edit_input_block(block: &mut syn::Block, edit: InputDefinitionEdit) {
        assert!(!block.stmts.is_empty());
        match edit {
            InputDefinitionEdit::Drift => {
                let replacement: syn::Block = syn::parse_quote!({ loop {} });
                assert_ne!(
                    block.to_token_stream().to_string(),
                    replacement.to_token_stream().to_string()
                );
                *block = replacement;
            }
            InputDefinitionEdit::UnknownCall => {
                let unknown: syn::Stmt = syn::parse_quote!(self.unknown_input_stack_call()?;);
                assert!(
                    !block
                        .stmts
                        .iter()
                        .any(|statement| statement.to_token_stream().to_string()
                            == unknown.to_token_stream().to_string())
                );
                block.stmts.insert(0, unknown);
            }
            InputDefinitionEdit::Missing | InputDefinitionEdit::Duplicate => {
                panic!("definition edit, not block edit")
            }
        }
    }

    // Negative controls edit already-matched original syntax DATA only. This
    // is not a second source reader/matcher or a replacement generated Recipe.
    fn edited_input_definition(
        definitions: &[(SourceRole, syn::Item)],
        function: InputFunction,
        edit: InputDefinitionEdit,
    ) -> Vec<(SourceRole, syn::Item)> {
        let (role, owner, name) = input_definition_identity(function);
        let indices: Vec<_> = definitions
            .iter()
            .enumerate()
            .filter_map(|(index, (actual_role, source_item))| {
                if *actual_role != role {
                    return None;
                }
                match (owner, source_item) {
                    (None, syn::Item::Fn(selected_fn)) if selected_fn.sig.ident == name => {
                        Some(index)
                    }
                    (Some(expected_owner), syn::Item::Impl(selected_impl))
                        if selected_impl.self_ty.to_token_stream().to_string()
                            == expected_owner =>
                    {
                        Some(index)
                    }
                    _ => None,
                }
            })
            .collect();
        assert_eq!(indices.len(), 1, "original source owner before-state");
        let index = indices[0];
        let mut changed = definitions.to_vec();
        if let syn::Item::Impl(implementation) = &mut changed[index].1 {
            let methods: Vec<_> = implementation
                .items
                .iter()
                .enumerate()
                .filter_map(|(method_index, item)| {
                    matches!(item, syn::ImplItem::Fn(method) if method.sig.ident == name)
                        .then_some(method_index)
                })
                .collect();
            assert_eq!(methods.len(), 1, "original method before-state");
            let method = methods[0];
            match edit {
                InputDefinitionEdit::Missing => {
                    implementation.items.remove(method);
                }
                InputDefinitionEdit::Duplicate => {
                    implementation
                        .items
                        .push(implementation.items[method].clone());
                }
                InputDefinitionEdit::Drift | InputDefinitionEdit::UnknownCall => {
                    let syn::ImplItem::Fn(selected) = &mut implementation.items[method] else {
                        panic!("selected method");
                    };
                    edit_input_block(&mut selected.block, edit);
                }
            }
        } else {
            match edit {
                InputDefinitionEdit::Missing => {
                    changed.remove(index);
                }
                InputDefinitionEdit::Duplicate => {
                    changed.push(changed[index].clone());
                }
                InputDefinitionEdit::Drift | InputDefinitionEdit::UnknownCall => {
                    let syn::Item::Fn(selected) = &mut changed[index].1 else {
                        panic!("selected function");
                    };
                    edit_input_block(&mut selected.block, edit);
                }
            }
        }
        changed
    }

    fn assert_input_definition_refusals(
        definitions: &[(SourceRole, syn::Item)],
        expected: &InputStackContract,
    ) {
        for (function, _) in &expected.frames {
            for (edit, refusal) in [
                (
                    InputDefinitionEdit::Missing,
                    InputStackRefusal::MissingFunction(*function),
                ),
                (
                    InputDefinitionEdit::Duplicate,
                    InputStackRefusal::DuplicateFunction(*function),
                ),
                (
                    InputDefinitionEdit::Drift,
                    InputStackRefusal::SourceDrift(*function),
                ),
            ] {
                let changed = edited_input_definition(definitions, *function, edit);
                assert_eq!(derive_input_stack(&changed), Err(refusal));
            }
        }
        let changed = edited_input_definition(
            definitions,
            InputFunction::Visit,
            InputDefinitionEdit::UnknownCall,
        );
        assert_eq!(
            derive_input_stack(&changed),
            Err(InputStackRefusal::UnsupportedOwnCall(input_site(
                InputFunction::Visit,
                syn::parse_quote!(self.unknown_input_stack_call()),
                0
            ),))
        );
    }

    fn assert_actual_input_stack(seed: &CapturedSeed, view: ValidationView<'_>) -> InputStackData {
        let (definitions, actual) = handoff::with_current_sources(seed, view, |inputs| {
            work::matched_context_definitions(inputs, seed, view).map(|definitions| {
                let actual = derive_input_stack(&definitions);
                (definitions, actual)
            })
        })
        .unwrap();
        // Compare only after the source owner's closing checks. Literal DATA
        // is the oracle, not evidence that the original graph has been derived.
        let expected = expected_input_stack();
        assert_eq!(actual.as_ref(), Ok(&expected));
        assert_input_call_census_controls(&definitions, actual.as_ref().unwrap());
        assert_input_definition_refusals(&definitions, &expected);
        assert_input_profile_refusals(&definitions, &expected);
        assert_input_type_profile_refuses(&definitions, &expected);
        assert_input_unavailable_frame_categories();
        assert_retained_input_stack(&definitions, &expected);
        InputStackData { result: actual }
    }

    fn assert_input_call_census_controls(
        definitions: &[(SourceRole, syn::Item)],
        contract: &InputStackContract,
    ) {
        let census = contract
            .frames
            .iter()
            .map(|(function, _)| {
                let (role, owner, name) = input_definition_identity(*function);
                let source = work::stack_function(definitions, role, owner, name)
                    .unwrap_or_else(|_| panic!("missing input stack source: {name}"));
                (
                    *function,
                    super::operations::source_syntax::original_calls(name, source.body()),
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(census.len(), 10);
        assert!(super::input_derivation::input_call_coverage(
            &census, contract
        ));
        for ordinal in 0..contract.dependencies.len() {
            let mut changed = contract.clone();
            changed.dependencies.remove(ordinal);
            assert!(
                !super::input_derivation::input_call_coverage(&census, &changed),
                "input dependency {ordinal}"
            );
        }
        for ordinal in 0..contract.calls.len() {
            let mut changed = contract.clone();
            changed.calls.remove(ordinal);
            assert!(
                !super::input_derivation::input_call_coverage(&census, &changed),
                "input own-call {ordinal}"
            );
        }
        let mut missing_owner = census.clone();
        missing_owner.pop().unwrap();
        assert!(!super::input_derivation::input_call_coverage(
            &missing_owner,
            contract
        ));
    }

    #[test]
    fn explicit_stack_call_census_requires_each_named_owner_and_dependency() {
        let body: syn::Block = syn::parse_quote!({
            let _ = value.checked_add(1).ok_or(FakeError::Overflow)?;
            Some(fake_owner())
        });
        let calls = super::operations::source_syntax::original_calls("fake_function", &body);
        assert_eq!(calls.len(), 4);
        let owned = vec![("fake_owner ()".to_owned(), 0)];
        let slots = vec![(
            "value . checked_add (1)".to_owned(),
            0,
            "u64::checked_add / Option::ok_or",
        )];
        assert!(super::calls_have_stack_coverage(&calls, &owned, &slots));
        assert!(!super::calls_have_stack_coverage(&calls, &[], &slots));
        assert!(!super::calls_have_stack_coverage(&calls, &owned, &[]));
        let mut drift = calls.clone();
        drift.last_mut().unwrap().ordinal = 0;
        assert!(!super::calls_have_stack_coverage(&drift, &owned, &slots));
        let hidden: syn::Block = syn::parse_quote!({ Some(fake_uncovered()) });
        let hidden_calls =
            super::operations::source_syntax::original_calls("fake_function", &hidden);
        assert_eq!(hidden_calls.len(), 2);
        assert!(!super::calls_have_stack_coverage(&hidden_calls, &[], &[]));
        let repeated: syn::Block = syn::parse_quote!({
            fake_owner();
            fake_owner();
        });
        let repeated_calls =
            super::operations::source_syntax::original_calls("fake_function", &repeated);
        assert_eq!(repeated_calls.len(), 2);
        assert!(!super::calls_have_stack_coverage(
            &repeated_calls,
            &owned,
            &[]
        ));
        assert!(super::calls_have_stack_coverage(
            &repeated_calls,
            &[
                ("fake_owner ()".to_owned(), 0),
                ("fake_owner ()".to_owned(), 1)
            ],
            &[]
        ));
        let repeated_adapter: syn::Block = syn::parse_quote!({
            value.checked_add(1).ok_or(FakeError::Overflow)?;
            value.checked_add(1).ok_or(FakeError::Overflow)?;
        });
        let adapter_calls =
            super::operations::source_syntax::original_calls("fake_function", &repeated_adapter);
        assert_eq!(adapter_calls.len(), 4);
        assert!(!super::calls_have_stack_coverage(
            &adapter_calls,
            &[],
            &slots
        ));
        assert!(super::calls_have_stack_coverage(
            &adapter_calls,
            &[],
            &[
                slots[0].clone(),
                (
                    "value . checked_add (1)".to_owned(),
                    1,
                    "u64::checked_add / Option::ok_or"
                )
            ]
        ));
    }

    fn symbolic_input_own(
        function: &'static str,
        constant: u64,
        containers: u64,
    ) -> InputSymbolicTerm {
        InputSymbolicTerm {
            symbol: InputStackSymbol::OwnFunction(function),
            coefficient: InputDepthCoefficient {
                constant,
                containers,
            },
        }
    }

    fn symbolic_input_slot(
        function: &'static str,
        expression: syn::Expr,
        phase: &'static str,
        operation: &'static str,
    ) -> InputSymbolicTerm {
        InputSymbolicTerm {
            symbol: InputStackSymbol::WholeOperation {
                slot: super::InputDependencyStackSlot {
                    function,
                    expression: expression.into_token_stream().to_string(),
                    occurrence: 0,
                    phase,
                    operation,
                },
                target: InputTargetValue::Unknown,
            },
            coefficient: InputDepthCoefficient {
                constant: 1,
                containers: 0,
            },
        }
    }

    fn symbolic_input_callback(function: &'static str, expression: syn::Expr) -> InputSymbolicTerm {
        InputSymbolicTerm {
            symbol: InputStackSymbol::OwnCallback {
                function,
                expression: expression.into_token_stream().to_string(),
                occurrence: 0,
            },
            coefficient: InputDepthCoefficient {
                constant: 1,
                containers: 0,
            },
        }
    }

    fn symbolic_input_operation(term: &InputSymbolicTerm) -> Option<(&str, &str)> {
        match &term.symbol {
            InputStackSymbol::WholeOperation { slot, target } => {
                assert_eq!(*target, InputTargetValue::Unknown);
                assert_eq!(
                    term.coefficient,
                    InputDepthCoefficient {
                        constant: 1,
                        containers: 0
                    }
                );
                Some((slot.phase, slot.operation))
            }
            InputStackSymbol::OwnFunction(_) | InputStackSymbol::OwnCallback { .. } => None,
        }
    }

    fn assert_input_symbolic_literal_paths(formula: &InputSymbolicFormula) {
        assert_eq!(formula.root_function(), Some("measure_schema_input"));
        assert_input_symbolic_depth_paths(formula);
        assert_input_symbolic_argument_paths(formula);
        assert_input_symbolic_serialization_paths(formula);
        assert_input_symbolic_mapped_error_paths(formula);
        assert_input_symbolic_retirement_paths(formula);
        assert_input_symbolic_retirement_exclusions(formula);
    }

    fn assert_input_symbolic_depth_paths(formula: &InputSymbolicFormula) {
        // Literal path oracles never call the contract projector or formula method.
        let root = symbolic_input_own("measure_schema_input", 1, 0);
        let visit = symbolic_input_own("visit", 1, 1);
        let enter = symbolic_input_own("enter_container", 1, 0);
        assert!(formula.paths.contains(&InputSymbolicPath {
            terms: vec![root.clone(), visit.clone()],
        }));
        assert!(
            formula.paths.contains(&InputSymbolicPath {
                terms: vec![root.clone(), visit.clone(), enter],
            }),
            "a rejected root container retains one visit even at D=0"
        );
        let actual_visit = formula
            .paths
            .iter()
            .flat_map(|path| &path.terms)
            .find(|term| term.symbol == InputStackSymbol::OwnFunction("visit"))
            .expect("the derived formula retains visit frames");
        assert_eq!(
            actual_visit.coefficient,
            InputDepthCoefficient {
                constant: 1,
                containers: 1
            }
        );
    }

    fn assert_input_symbolic_argument_paths(formula: &InputSymbolicFormula) {
        let root = symbolic_input_own("measure_schema_input", 1, 0);
        let visit = symbolic_input_own("visit", 1, 1);
        let argument = symbolic_input_slot(
            "charge_string",
            syn::parse_quote!(text.len()),
            "call_argument",
            "str::len",
        );
        assert!(formula.paths.contains(&InputSymbolicPath {
            terms: vec![
                root.clone(),
                visit.clone(),
                symbolic_input_own("charge_string", 1, 0),
                argument.clone()
            ],
        }));
        assert!(
            formula
                .paths
                .iter()
                .filter(|path| path.terms.contains(&argument))
                .all(|path| {
                    !path.terms.iter().any(|term| {
                        term.symbol == InputStackSymbol::OwnFunction("check_string_len")
                    })
                }),
            "argument evaluation must finish before entering its callee"
        );
    }

    fn assert_input_symbolic_serialization_paths(formula: &InputSymbolicFormula) {
        let root = symbolic_input_own("measure_schema_input", 1, 0);
        let visit = symbolic_input_own("visit", 1, 1);
        let serializer = symbolic_input_slot(
            "serialized_json_bytes",
            syn::parse_quote!(serde_json::to_writer(&mut counter, value)),
            "serialization",
            "serde_json::to_writer (including provided Write protocol)",
        );
        let counter = symbolic_input_own("write", 1, 0);
        let adapter = symbolic_input_slot(
            "write",
            syn::parse_quote!(
                u64::try_from(buf.len())
                    .ok()
                    .and_then(|len| self.0.checked_add(len))
                    .ok_or_else(|| io::Error::other("JSON size overflow"))
            ),
            "callback_adapter",
            "Option::ok_or_else",
        );
        let callback = symbolic_input_callback(
            "write",
            syn::parse_quote!(|| io::Error::other("JSON size overflow")),
        );
        let nested = symbolic_input_slot(
            "write",
            syn::parse_quote!(io::Error::other("JSON size overflow")),
            "callback_nested",
            "io::Error::other",
        );
        assert!(
            formula.paths.contains(&InputSymbolicPath {
                terms: vec![
                    root.clone(),
                    visit.clone(),
                    symbolic_input_own("serialized_json_bytes", 1, 0),
                    serializer,
                    counter,
                    adapter,
                    callback,
                    nested
                ],
            }),
            "serializer, Counter and its source callback coexist with the nested requirement"
        );
    }

    fn assert_input_symbolic_mapped_error_paths(formula: &InputSymbolicFormula) {
        let root = symbolic_input_own("measure_schema_input", 1, 0);
        let visit = symbolic_input_own("visit", 1, 1);
        let error_adapter = symbolic_input_slot(
            "visit",
            syn::parse_quote!(
                serialized_json_bytes(value)
                    .map_err(|_serialization| SchemaInputError::Representation)
            ),
            "callback_adapter",
            "Result::map_err",
        );
        let error_callback = symbolic_input_callback(
            "visit",
            syn::parse_quote!(|_serialization| SchemaInputError::Representation),
        );
        let error_drop = symbolic_input_slot(
            "visit",
            syn::parse_quote!(
                serialized_json_bytes(value)
                    .map_err(|_serialization| SchemaInputError::Representation)
            ),
            "cleanup",
            "mapped serialization error cleanup",
        );
        assert!(formula.paths.contains(&InputSymbolicPath {
            terms: vec![root, visit, error_adapter, error_callback, error_drop],
        }));
        assert!(
            formula
                .paths
                .iter()
                .filter(|path| path.terms.iter().any(|term| {
                    symbolic_input_operation(term).is_some_and(|(_, operation)| {
                        operation == "mapped serialization error cleanup"
                    })
                }))
                .all(|path| !path.terms.iter().any(|term| {
                    matches!(
                        &term.symbol,
                        InputStackSymbol::OwnFunction("serialized_json_bytes" | "write" | "flush")
                    ) || symbolic_input_operation(term)
                        .is_some_and(|(phase, _)| phase == "serialization")
                })),
            "mapped-error cleanup runs after the serializer and Counter have returned"
        );
    }

    fn assert_input_symbolic_retirement_paths(formula: &InputSymbolicFormula) {
        for operation in [
            "IntoIterator::into_iter(&[Value])",
            "Iterator::next (borrowed array slice)",
            "borrowed array iterator retirement",
            "IntoIterator::into_iter(&serde_json::Map)",
            "Iterator::next (borrowed serde_json::Map entries)",
            "borrowed object iterator retirement",
            "borrowed array iterator cleanup",
            "borrowed object iterator cleanup",
            "Counter local cleanup",
        ] {
            assert!(
                formula
                    .paths
                    .iter()
                    .any(|path| path.terms.iter().any(|term| {
                        symbolic_input_operation(term)
                            .is_some_and(|(_, actual)| actual == operation)
                    })),
                "missing serial operation/drop alternative: {operation}"
            );
        }
    }

    fn assert_input_symbolic_retirement_exclusions(formula: &InputSymbolicFormula) {
        for path in &formula.paths {
            let iterator_operations = path
                .terms
                .iter()
                .filter_map(symbolic_input_operation)
                .filter(|(phase, operation)| {
                    matches!(
                        *phase,
                        "iterator_construction" | "iterator_next" | "iterator_retirement"
                    ) || matches!(
                        *operation,
                        "borrowed array iterator cleanup" | "borrowed object iterator cleanup"
                    )
                })
                .count();
            assert!(
                iterator_operations <= 1,
                "iterator setup, next and retirement are not simultaneous calls"
            );
            if path.terms.iter().any(|term| {
                symbolic_input_operation(term)
                    .is_some_and(|(phase, _)| phase == "cleanup" || phase == "iterator_retirement")
            }) {
                assert!(!path.terms.iter().any(|term| matches!(&term.symbol,
                    InputStackSymbol::WholeOperation { slot, .. } if slot.phase == "serialization"
                )), "local retirement does not retain the returned serializer");
            }
        }
    }

    #[test]
    fn input_symbolic_formula_retains_literal_paths_and_exclusions() {
        let data = InputStackData {
            result: Ok(expected_input_stack()),
        };
        let formula = data
            .symbolic_formula()
            .expect("matched input contract must produce symbolic DATA");
        assert_input_symbolic_literal_paths(&formula);
        assert_eq!(data.target_frames_unavailable(), Some(true));
        assert_input_symbolic_root_refusals(&formula);
    }

    fn assert_input_symbolic_root_refusals(formula: &InputSymbolicFormula) {
        let mut empty = formula.clone();
        empty.paths.clear();
        assert_eq!(empty.root_function(), None);
        let mut missing = formula.clone();
        missing.paths.first_mut().unwrap().terms.clear();
        assert_eq!(missing.root_function(), None);
        let mut changed_root = formula.clone();
        changed_root
            .paths
            .first_mut()
            .unwrap()
            .terms
            .first_mut()
            .unwrap()
            .symbol = InputStackSymbol::OwnFunction("fake_other_input_root");
        assert_eq!(changed_root.root_function(), None);
        let mut changed_depth = formula.clone();
        changed_depth
            .paths
            .first_mut()
            .unwrap()
            .terms
            .first_mut()
            .unwrap()
            .coefficient = InputDepthCoefficient {
            constant: 1,
            containers: 1,
        };
        assert_eq!(changed_depth.root_function(), None);
    }

    #[test]
    fn input_symbolic_formula_consumes_private_dependency_data() {
        let mut contract = expected_input_stack();
        assert_eq!(
            contract.dependencies[0].operation,
            "u64::checked_add / Option::ok_or"
        );
        contract.dependencies[0].operation = "fixture changed whole-operation requirement";
        let data = InputStackData {
            result: Ok(contract),
        };
        let formula = data
            .symbolic_formula()
            .expect("private synthetic contract must be projected");
        assert!(
            formula
                .paths
                .iter()
                .any(|path| path.terms.iter().any(|term| {
                    symbolic_input_operation(term).is_some_and(|(_, operation)| {
                        operation == "fixture changed whole-operation requirement"
                    })
                })),
            "the formula must consume its own contract, not the literal oracle"
        );
        assert!(!formula.paths.iter().any(|path| path.terms.iter().any(|term| {
            matches!(&term.symbol, InputStackSymbol::WholeOperation { slot, .. }
                if slot.function == "charge_bytes" && slot.operation == "u64::checked_add / Option::ok_or")
        })));
        assert_eq!(data.target_frames_unavailable(), Some(true));
    }

    #[test]
    fn input_symbolic_formula_preserves_source_refusal() {
        let data = InputStackData {
            result: Err(InputStackRefusal::MissingFunction(InputFunction::Visit)),
        };
        assert_eq!(
            data.symbolic_formula(),
            Err(InputSymbolicRefusal::SourceContract)
        );
    }

    fn assert_input_unavailable_frame_categories() {
        type Slot = fn(&mut InputStackContract) -> &mut Option<FrameBytes>;
        let slots: [Slot; 10] = [
            |contract| &mut contract.frames.first_mut().unwrap().1,
            |contract| &mut contract.dependencies.first_mut().unwrap().bytes,
            |contract| {
                &mut contract
                    .calls
                    .iter_mut()
                    .find_map(|call| call.arguments.first_mut())
                    .unwrap()
                    .bytes
            },
            |contract| &mut contract.serialization.slot.bytes,
            |contract| &mut contract.iterations.first_mut().unwrap().construction.bytes,
            |contract| &mut contract.iterations.first_mut().unwrap().next.bytes,
            |contract| &mut contract.iterations.first_mut().unwrap().retirement.bytes,
            |contract| &mut contract.own_callbacks.first_mut().unwrap().bytes,
            |contract| &mut contract.own_callbacks.first_mut().unwrap().adapter.bytes,
            |contract| {
                &mut contract
                    .own_callbacks
                    .iter_mut()
                    .find_map(|callback| callback.nested_slots.first_mut())
                    .unwrap()
                    .bytes
            },
        ];
        let mut outcomes = Vec::new();
        for slot in slots {
            let mut contract = expected_input_stack();
            assert_eq!(*slot(&mut contract), None);
            *slot(&mut contract) = Some(FrameBytes(17));
            let retained = InputStackData {
                result: Ok(contract),
            };
            outcomes.push(retained.target_frames_unavailable());
        }
        assert_eq!(
            outcomes,
            vec![Some(false); 10],
            "every own, argument, serialization, iteration and callback frame category must remain explicit"
        );

        let dependency_slots: [Slot; 8] = [
            |contract| &mut contract.dependencies.first_mut().unwrap().bytes,
            |contract| {
                &mut contract
                    .calls
                    .iter_mut()
                    .find_map(|call| call.arguments.first_mut())
                    .unwrap()
                    .bytes
            },
            |contract| &mut contract.serialization.slot.bytes,
            |contract| &mut contract.iterations.first_mut().unwrap().construction.bytes,
            |contract| &mut contract.iterations.first_mut().unwrap().next.bytes,
            |contract| &mut contract.iterations.first_mut().unwrap().retirement.bytes,
            |contract| &mut contract.own_callbacks.first_mut().unwrap().adapter.bytes,
            |contract| {
                &mut contract
                    .own_callbacks
                    .iter_mut()
                    .find_map(|callback| callback.nested_slots.first_mut())
                    .unwrap()
                    .bytes
            },
        ];
        let mut slot_refusals = Vec::new();
        for slot in dependency_slots {
            let mut contract = expected_input_stack();
            *slot(&mut contract) = Some(FrameBytes(17));
            slot_refusals.push(
                InputStackData {
                    result: Ok(contract),
                }
                .source_dependency_stack_slots()
                .is_none(),
            );
        }
        assert_eq!(
            slot_refusals,
            vec![true; 8],
            "every projected whole-operation dependency refuses target bytes"
        );
    }

    fn assert_retained_input_stack(
        definitions: &[(SourceRole, syn::Item)],
        expected: &InputStackContract,
    ) {
        let original = super::input_stack_data(definitions);
        let Some(slots) = original.source_dependency_stack_slots() else {
            panic!("the retained input contract has dependency stack slots");
        };
        let expression: syn::Expr = syn::parse_quote!(buf.len());
        for occurrence in [0, 1] {
            assert!(
                slots.iter().any(|slot| slot.function == "write"
                    && slot.expression == super::operations::source_syntax::tokens(&expression)
                    && slot.occurrence == occurrence
                    && slot.operation == "slice::len"),
                "each Counter::write length call has a stack slot: {occurrence}"
            );
        }
        assert_input_phase_counts(&slots, expected);
        assert_input_operation_inventory(&slots);
        assert_input_stack_refusal_controls(definitions, expected, &original);
    }

    fn assert_input_phase_counts(
        slots: &[super::InputDependencyStackSlot],
        expected: &InputStackContract,
    ) {
        let phase_count = |phase| slots.iter().filter(|slot| slot.phase == phase).count();
        assert_eq!(phase_count("serialization"), 1);
        assert_eq!(
            phase_count("direct_dependency"),
            expected.dependencies.len()
        );
        assert_eq!(
            phase_count("call_argument"),
            expected
                .calls
                .iter()
                .map(|call| call.arguments.len())
                .sum::<usize>()
        );
        assert_eq!(
            phase_count("iterator_construction"),
            expected.iterations.len()
        );
        assert_eq!(phase_count("iterator_next"), expected.iterations.len());
        assert_eq!(
            phase_count("iterator_retirement"),
            expected.iterations.len()
        );
        assert_eq!(
            phase_count("callback_adapter"),
            expected.own_callbacks.len()
        );
        assert_eq!(
            phase_count("callback_nested"),
            expected
                .own_callbacks
                .iter()
                .map(|callback| callback.nested_slots.len())
                .sum::<usize>()
        );
        assert_eq!(phase_count("cleanup"), expected.cleanup.len());
    }

    fn assert_input_operation_inventory(slots: &[super::InputDependencyStackSlot]) {
        let operation_counts = slots.iter().fold(BTreeMap::new(), |mut counts, slot| {
            let count = counts
                .entry((slot.phase, slot.operation))
                .or_insert(0_usize);
            *count = count
                .checked_add(1)
                .expect("source slot count is bounded by the collected slots");
            counts
        });
        assert_eq!(
            operation_counts,
            BTreeMap::from([
                (
                    (
                        "serialization",
                        "serde_json::to_writer (including provided Write protocol)"
                    ),
                    1,
                ),
                (("direct_dependency", "u64::checked_add / Option::ok_or"), 2),
                (("direct_dependency", "u64::try_from / Result::ok"), 2),
                (("direct_dependency", "Option::ok_or"), 1),
                (("direct_dependency", "u64::checked_sub / Option::ok_or"), 1),
                (("direct_dependency", "u32::checked_add / Option::ok_or"), 1),
                (("direct_dependency", "u32::max"), 1),
                (("direct_dependency", "Counter::default (fresh zero)"), 1),
                (("direct_dependency", "slice::len"), 2),
                (("call_argument", "str::len"), 1),
                (
                    ("iterator_construction", "IntoIterator::into_iter(&[Value])"),
                    1
                ),
                (
                    (
                        "iterator_construction",
                        "IntoIterator::into_iter(&serde_json::Map)"
                    ),
                    1
                ),
                (
                    ("iterator_next", "Iterator::next (borrowed array slice)"),
                    1
                ),
                (
                    (
                        "iterator_next",
                        "Iterator::next (borrowed serde_json::Map entries)"
                    ),
                    1
                ),
                (
                    ("iterator_retirement", "borrowed array iterator retirement"),
                    1
                ),
                (
                    ("iterator_retirement", "borrowed object iterator retirement"),
                    1
                ),
                (("callback_adapter", "Option::and_then"), 2),
                (("callback_adapter", "Option::ok_or_else"), 1),
                (("callback_adapter", "Result::map_err"), 2),
                (("callback_nested", "u64::checked_add"), 2),
                (("callback_nested", "io::Error::other"), 1),
                (
                    (
                        "callback_nested",
                        "serde_json::Error retirement at callback exit"
                    ),
                    2
                ),
                (("cleanup", "borrowed array iterator cleanup"), 1),
                (("cleanup", "borrowed object iterator cleanup"), 1),
                (("cleanup", "Counter local cleanup"), 1),
                (("cleanup", "mapped serialization error cleanup"), 2),
            ]),
            "the source-slot inventory pins operation identity, not just phase totals"
        );
    }

    fn assert_input_stack_refusal_controls(
        definitions: &[(SourceRole, syn::Item)],
        expected: &InputStackContract,
        original: &super::InputStackData,
    ) {
        let mut duplicate = expected.clone();
        let Some(first_dependency) = duplicate.dependencies.first().cloned() else {
            panic!("the input contract has a direct dependency");
        };
        duplicate.dependencies.push(first_dependency);
        assert!(
            InputStackData {
                result: Ok(duplicate)
            }
            .source_dependency_stack_slots()
            .is_none(),
            "duplicate source dependency identities refuse"
        );
        let mut relabeled_duplicate = expected.clone();
        let Some(mut duplicate_site) = relabeled_duplicate.dependencies.first().cloned() else {
            panic!("the input contract has a direct dependency");
        };
        duplicate_site.operation = "unreviewed alternate operation";
        relabeled_duplicate.dependencies.push(duplicate_site);
        assert!(
            InputStackData {
                result: Ok(relabeled_duplicate)
            }
            .source_dependency_stack_slots()
            .is_none(),
            "the operation label cannot disguise a duplicate source site and phase"
        );
        let mut outcomes = Vec::new();
        for (edit, refusal) in [
            (
                InputDefinitionEdit::Missing,
                InputStackRefusal::MissingFunction(InputFunction::CounterFlush),
            ),
            (
                InputDefinitionEdit::Duplicate,
                InputStackRefusal::DuplicateFunction(InputFunction::CounterFlush),
            ),
            (
                InputDefinitionEdit::Drift,
                InputStackRefusal::SourceDrift(InputFunction::CounterFlush),
            ),
        ] {
            let changed = edited_input_definition(definitions, InputFunction::CounterFlush, edit);
            let retained = super::input_stack_data(&changed);
            outcomes.push((
                retained.result == Err(refusal),
                retained.own_frame_count(),
                retained.target_frames_unavailable(),
            ));
        }
        assert_eq!(
            original.result.as_ref(),
            Ok(expected),
            "the report input-stack seam must retain the entire original projection"
        );
        assert_eq!(original.own_frame_count(), Some(10));
        assert_eq!(original.target_frames_unavailable(), Some(true));
        assert_eq!(
            outcomes,
            vec![(true, None, None); 3],
            "retained input-stack data must preserve distinct selection/profile refusals"
        );
    }

    fn assert_input_type_profile_refuses(
        definitions: &[(SourceRole, syn::Item)],
        expected: &InputStackContract,
    ) {
        let mut changed = definitions.to_vec();
        let mut edits = 0_usize;
        for (role, item) in &mut changed {
            if *role == SourceRole::Input
                && let syn::Item::Struct(structure) = item
                && structure.ident == "InputMeasurement"
            {
                structure.attrs.push(syn::parse_quote!(#[repr(C)]));
                edits = edits.checked_add(1).unwrap();
            }
        }
        assert_eq!(edits, 1);
        for (function, _) in &expected.frames {
            let (role, owner, name) = input_definition_identity(*function);
            let original = work::stack_function(definitions, role, owner, name)
                .unwrap_or_else(|_| panic!("unique original function"));
            let source = work::stack_function(&changed, role, owner, name)
                .unwrap_or_else(|_| panic!("unique changed function"));
            assert!(original.matches_profile());
            assert!(source.matches_profile());
            assert_eq!(
                source.body().to_token_stream().to_string(),
                original.body().to_token_stream().to_string(),
            );
        }
        assert!(!work::stack_profile_matches(&changed, SourceRole::Input));
        assert!(work::stack_profile_matches(&changed, SourceRole::JsonSize));
        assert_eq!(
            derive_input_stack(&changed),
            Err(InputStackRefusal::SourceDrift(InputFunction::Measure)),
        );
    }

    fn assert_input_profile_refusals(
        definitions: &[(SourceRole, syn::Item)],
        expected: &InputStackContract,
    ) {
        for (method_control, refusal) in [
            (true, InputFunction::CounterFlush),
            (false, InputFunction::SerializedBytes),
        ] {
            let mut changed = definitions.to_vec();
            let mut edits = 0_usize;
            for (role, item) in &mut changed {
                if *role != SourceRole::JsonSize {
                    continue;
                }
                let attributes = if method_control
                    && let syn::Item::Impl(implementation) = item
                    && implementation.self_ty.to_token_stream().to_string() == "Counter"
                {
                    implementation.items.iter_mut().find_map(|member| {
                        if let syn::ImplItem::Fn(function) = member
                            && function.sig.ident == "flush"
                        {
                            Some(&mut function.attrs)
                        } else {
                            None
                        }
                    })
                } else if !method_control
                    && let syn::Item::Struct(structure) = item
                    && structure.ident == "Counter"
                {
                    Some(&mut structure.attrs)
                } else {
                    None
                };
                if let Some(selected_attrs) = attributes {
                    selected_attrs.push(if method_control {
                        syn::parse_quote!(#[inline(never)])
                    } else {
                        syn::parse_quote!(#[repr(C)])
                    });
                    edits = edits.checked_add(1).unwrap();
                }
            }
            assert_eq!(edits, 1);
            for (function, _) in &expected.frames {
                let (role, owner, name) = input_definition_identity(*function);
                let original = work::stack_function(definitions, role, owner, name)
                    .unwrap_or_else(|_| panic!("unique original function"));
                let source = work::stack_function(&changed, role, owner, name)
                    .unwrap_or_else(|_| panic!("unique changed function"));
                assert!(original.matches_profile());
                assert_eq!(
                    source.body().to_token_stream().to_string(),
                    original.body().to_token_stream().to_string(),
                );
                assert_eq!(
                    source.matches_profile(),
                    !method_control || *function != InputFunction::CounterFlush,
                );
            }
            assert!(work::stack_profile_matches(&changed, SourceRole::Input));
            assert!(!work::stack_profile_matches(&changed, SourceRole::JsonSize));
            assert_eq!(
                derive_input_stack(&changed),
                Err(InputStackRefusal::SourceDrift(refusal)),
            );
        }
    }

    fn readiness_test_op(lexical: &[usize], ty: model::Ty, kind: Kind) -> Op {
        let site = Site {
            function: 3,
            lexical: lexical.to_vec(),
        };
        Op {
            value: model::Binding {
                ty,
                place: String::new(),
                borrowed: false,
                origin: model::Origin::Temporary(site.clone()),
                declaration: None,
            },
            site,
            kind,
        }
    }

    fn readiness_test_cell(ordinal: usize, symbol: &str) -> Op {
        let program = format!("__fakemarker_impl::{symbol}");
        let cell = model::Binding {
            ty: model::Ty::LazyRegex(program.clone()),
            place: symbol.to_owned(),
            borrowed: true,
            origin: model::Origin::Static(program),
            declaration: None,
        };
        let mut source = readiness_test_op(
            &[0, ordinal, 1, 0, 0],
            cell.ty.clone(),
            Kind::Value(model::Atom::Place),
        );
        source.value = cell.clone();
        let mut read = readiness_test_op(
            &[0, ordinal, 1, 0],
            model::Ty::Option(Box::new(model::Ty::Regex)),
            Kind::Primitive {
                lemma: Primitive::Readiness,
                callee: format!("{:?}::as_ref", cell.ty),
                receiver: Some(cell.clone()),
                arguments: vec![source],
                source_calls: Vec::new(),
            },
        );
        read.value.borrowed = true;
        read.value.place = cell.place.clone();
        read.value.origin = cell.origin.clone();
        read
    }

    fn readiness_test_probe(ordinal: usize, symbol: &str, accumulator: &model::Binding) -> Op {
        let read = readiness_test_cell(ordinal, symbol);
        let place = read.value.place.clone();
        let origin = read.value.origin.clone();
        let mut predicate = readiness_test_op(
            &[0, ordinal, 1],
            model::Ty::Bool,
            Kind::Primitive {
                lemma: Primitive::ValueAccess,
                callee: "Option(Regex)::is_some".to_owned(),
                receiver: Some(read.value.clone()),
                arguments: vec![read],
                source_calls: Vec::new(),
            },
        );
        predicate.value.place = place;
        predicate.value.origin = origin;
        let mut left = readiness_test_op(
            &[0, ordinal, 0],
            model::Ty::Bool,
            Kind::Value(model::Atom::Place),
        );
        left.value = accumulator.clone();
        readiness_test_op(
            &[0, ordinal],
            model::Ty::Unit,
            Kind::Evaluate(
                model::Action::AndAssign(accumulator.clone()),
                vec![left, predicate],
            ),
        )
    }

    fn readiness_test_accumulator() -> (Op, model::Binding) {
        let initialized = readiness_test_op(
            &[0, 0, 0],
            model::Ty::Bool,
            Kind::Value(model::Atom::Bool(true)),
        );
        let accumulator = model::Binding {
            ty: model::Ty::Bool,
            place: "ready".to_owned(),
            borrowed: false,
            origin: initialized.value.origin.clone(),
            declaration: Some(Site {
                function: 3,
                lexical: vec![0, 0],
            }),
        };
        let first = readiness_test_op(
            &[0, 0],
            model::Ty::Unit,
            Kind::Bind {
                pattern: model::Pattern::Binding("ready".to_owned()),
                bindings: vec![accumulator.clone()],
                value: Box::new(initialized),
            },
        );
        (first, accumulator)
    }

    fn readiness_test_recipe(two: bool) -> Recipe {
        let (first, accumulator) = readiness_test_accumulator();
        let mut steps = vec![first];
        let mut programs = Vec::new();
        if two {
            for (ordinal, symbol) in [(1, "FIRST_REGEX"), (2, "SECOND_REGEX")] {
                steps.push(readiness_test_probe(ordinal, symbol, &accumulator));
                programs.push(format!("__fakemarker_impl::{symbol}"));
            }
        }
        let mut returned =
            readiness_test_op(&[0, 3], model::Ty::Bool, Kind::Value(model::Atom::Place));
        returned.value = accumulator.clone();
        steps.push(returned);
        let body = readiness_test_op(
            &[0],
            model::Ty::Bool,
            Kind::Scope {
                label: None,
                steps,
                locals: vec![accumulator],
            },
        );
        let identity = "__fakemarker_impl::initialize_regexes".to_owned();
        Recipe {
            roots: vec![3],
            functions: BTreeMap::from([(
                3,
                model::Function {
                    identity: identity.clone(),
                    parameters: Vec::new(),
                    result: model::Ty::Bool,
                    body,
                },
            )]),
            initialization: BTreeMap::from([(identity, programs)]),
        }
    }

    #[test]
    fn generated_readiness_keeps_exact_eager_cell_sites_and_empty_owner_success() {
        let recipe = readiness_test_recipe(true);
        let source = generated_cell_readiness_source(&recipe, "FakeMarker").unwrap();
        assert_eq!(source.identity, "__fakemarker_impl::initialize_regexes");
        assert_eq!(source.function, 3);
        assert_eq!(
            source.declared_programs,
            [
                "__fakemarker_impl::FIRST_REGEX",
                "__fakemarker_impl::SECOND_REGEX",
            ]
        );
        assert_eq!(
            source
                .forced
                .iter()
                .map(|row| (
                    row.program.as_str(),
                    row.update.lexical.as_slice(),
                    row.predicate.lexical.as_slice(),
                    row.read.lexical.as_slice(),
                ))
                .collect::<Vec<_>>(),
            [
                (
                    "__fakemarker_impl::FIRST_REGEX",
                    [0, 1].as_slice(),
                    [0, 1, 1].as_slice(),
                    [0, 1, 1, 0].as_slice()
                ),
                (
                    "__fakemarker_impl::SECOND_REGEX",
                    [0, 2].as_slice(),
                    [0, 2, 1].as_slice(),
                    [0, 2, 1, 0].as_slice()
                ),
            ]
        );
        assert_eq!(source.initialized_true.lexical, [0, 0, 0]);
        assert_eq!(source.returned.lexical, [0, 3]);
        assert_eq!(source.original_body, recipe.functions[&3].body);
        let empty =
            generated_cell_readiness_source(&readiness_test_recipe(false), "FakeMarker").unwrap();
        assert!(empty.declared_programs.is_empty());
        assert!(empty.forced.is_empty());
        assert_eq!(empty.accumulator.ty, model::Ty::Bool);
    }

    fn readiness_test_steps(recipe: &mut Recipe) -> &mut Vec<Op> {
        let Kind::Scope { steps, .. } = &mut recipe.functions.get_mut(&3).unwrap().body.kind else {
            panic!("literal readiness scope");
        };
        steps
    }

    fn readiness_test_predicate(recipe: &mut Recipe) -> &mut Op {
        let Kind::Evaluate(_, operands) = &mut readiness_test_steps(recipe)[1].kind else {
            panic!("literal eager update");
        };
        &mut operands[1]
    }

    fn readiness_test_mutation(recipe: &mut Recipe, mutation: &str) {
        match mutation {
            "constant_true" => {
                recipe.functions.get_mut(&3).unwrap().body.kind =
                    Kind::Value(model::Atom::Bool(true));
            }
            "duplicate_inventory" => {
                let programs = recipe.initialization.values_mut().next().unwrap();
                programs.push(programs[0].clone());
            }
            "missing_cell" => {
                readiness_test_steps(recipe).remove(1);
            }
            "duplicate_cell" => {
                let accumulator = {
                    let Kind::Scope { locals, .. } = &recipe.functions[&3].body.kind else {
                        panic!("literal readiness locals");
                    };
                    locals[0].clone()
                };
                readiness_test_steps(recipe)[2] =
                    readiness_test_probe(2, "FIRST_REGEX", &accumulator);
            }
            _ => readiness_test_protocol_mutation(recipe, mutation),
        }
    }

    fn readiness_test_protocol_mutation(recipe: &mut Recipe, mutation: &str) {
        match mutation {
            "or_hidden_cell" => {
                let predicate = readiness_test_predicate(recipe).clone();
                let yes = readiness_test_op(
                    &[0, 1, 90],
                    model::Ty::Bool,
                    Kind::Value(model::Atom::Bool(true)),
                );
                *readiness_test_predicate(recipe) = readiness_test_op(
                    &[0, 1, 91],
                    model::Ty::Bool,
                    Kind::ShortCircuit(model::Junction::Or, vec![yes, predicate]),
                );
            }
            "short_circuit_accumulator" => {
                let Kind::Evaluate(action, _) = &mut readiness_test_steps(recipe)[1].kind else {
                    panic!("literal eager assignment");
                };
                let model::Action::AndAssign(target) = action else {
                    panic!("eager &=");
                };
                *action = model::Action::Assign(target.clone());
            }
            "wrong_predicate" => {
                let Kind::Primitive { callee, .. } = &mut readiness_test_predicate(recipe).kind
                else {
                    panic!("literal Option predicate");
                };
                *callee = "Option(Regex)::is_none".to_owned();
            }
            "wrong_cell_type" => {
                let Kind::Primitive { arguments, .. } = &mut readiness_test_predicate(recipe).kind
                else {
                    panic!("literal Option predicate");
                };
                let Kind::Primitive {
                    receiver: Some(cell),
                    ..
                } = &mut arguments[0].kind
                else {
                    panic!("literal cell read");
                };
                cell.ty = model::Ty::Regex;
            }
            "wrong_return" => {
                readiness_test_steps(recipe).last_mut().unwrap().kind =
                    Kind::Value(model::Atom::Bool(true));
            }
            _ => panic!("closed literal readiness-control roster"),
        }
    }

    #[test]
    fn generated_readiness_refuses_unforced_or_unbound_cells_before_claiming_success() {
        let original = readiness_test_recipe(true);
        assert_eq!(
            generated_cell_readiness_source(&original, "FakeMarker").map(|_| ()),
            Ok(())
        );
        let controls = [
            ("constant_true", GeneratedReadinessRefusal::Body),
            ("duplicate_inventory", GeneratedReadinessRefusal::Owner),
            ("missing_cell", GeneratedReadinessRefusal::Coverage),
            ("duplicate_cell", GeneratedReadinessRefusal::Coverage),
            ("or_hidden_cell", GeneratedReadinessRefusal::Cell),
            (
                "short_circuit_accumulator",
                GeneratedReadinessRefusal::Accumulator,
            ),
            ("wrong_predicate", GeneratedReadinessRefusal::Cell),
            ("wrong_cell_type", GeneratedReadinessRefusal::Cell),
            ("wrong_return", GeneratedReadinessRefusal::Accumulator),
        ];
        assert_eq!(controls.len(), 9);
        for (mutation, expected) in controls {
            let mut changed = original.clone();
            readiness_test_mutation(&mut changed, mutation);
            assert_ne!(changed, original, "{mutation}");
            assert_eq!(
                generated_cell_readiness_source(&changed, "FakeMarker"),
                Err(expected),
                "{mutation}"
            );
        }
    }

    fn classified(syntax: &syn::File) -> BodyOperations {
        operations::classify_source_body(syntax, &[], &[]).unwrap()
    }

    fn function(recipe: &Recipe, name: &str) -> usize {
        let mut matching = recipe
            .functions
            .iter()
            .filter(|(_, row)| row.identity == name);
        let (id, _) = matching.next().expect("exact fixture function");
        assert!(matching.next().is_none());
        *id
    }

    fn expected_calls(recipe: &Recipe) -> Vec<CallEdge> {
        let mut result = Vec::new();
        for (id, row) in &recipe.functions {
            model::walk(&row.body, &mut |op| {
                assert_eq!(op.site.function, *id);
                if let Kind::Call { target, .. } = &op.kind {
                    assert!(recipe.functions.contains_key(target));
                    result.push(CallEdge {
                        site: op.site.clone(),
                        target: *target,
                    });
                }
                Ok(())
            })
            .unwrap();
        }
        result
    }

    fn expected_frames(recipe: &Recipe) -> Vec<FrameKey> {
        let mut result: Vec<_> = recipe
            .functions
            .keys()
            .copied()
            .map(FrameKey::Function)
            .collect();
        for row in recipe.functions.values() {
            model::walk(&row.body, &mut |op| {
                if matches!(&op.kind, Kind::Callback { .. })
                    || matches!(&op.kind, Kind::Iterate { callee, .. } if callee == "Iterator::all")
                {
                    result.push(FrameKey::Callback(op.site.clone()));
                }
                Ok(())
            })
            .unwrap();
        }
        result
    }

    fn record_duties(op: &Op, result: &mut Vec<StackDuty>) {
        let mut push = |kind| {
            result.push(StackDuty {
                site: op.site.clone(),
                kind,
            });
        };
        if let Kind::Primitive { lemma, callee, .. } = &op.kind {
            push(DutyKind::Primitive(*lemma, callee.clone()));
        }
        if let Kind::Service(binding) = &op.kind {
            push(DutyKind::Service(binding.clone()));
        }
        if let Kind::Iterate {
            protocol,
            callee,
            parameters,
            ..
        }
        | Kind::Callback {
            protocol,
            callee,
            parameters,
            ..
        } = &op.kind
        {
            push(DutyKind::Primitive(*protocol, callee.clone()));
            if parameters.iter().any(model::needs_cleanup) {
                push(DutyKind::Cleanup);
            }
        }
        if matches!(
            &op.kind,
            Kind::Construct {
                cleanup: Some(_),
                ..
            }
        ) || matches!(&op.kind, Kind::Scope { locals, .. } if locals.iter().any(model::needs_cleanup))
        {
            push(DutyKind::Cleanup);
        }
    }

    fn expected_duties(recipe: &Recipe) -> Vec<StackDuty> {
        let mut result = Vec::new();
        for row in recipe.functions.values() {
            model::walk(&row.body, &mut |op| {
                record_duties(op, &mut result);
                Ok(())
            })
            .unwrap();
        }
        result
    }

    fn assert_duties(recipe: &Recipe, duties: &[StackDuty]) {
        let expected = expected_duties(recipe);
        assert_eq!(duties, expected.as_slice());
        for duty in duties {
            assert!(recipe.functions.contains_key(&duty.site.function));
            assert!(!duty.site.lexical.is_empty());
            match &duty.kind {
                DutyKind::Primitive(lemma, callee) => {
                    assert!(!callee.is_empty());
                    assert!(expected_duties(recipe).contains(&StackDuty {
                        site: duty.site.clone(),
                        kind: DutyKind::Primitive(*lemma, callee.clone()),
                    }));
                }
                DutyKind::Service(binding) => {
                    let mut found = false;
                    for row in recipe.functions.values() {
                        model::walk(&row.body, &mut |op| {
                            if let Kind::Service(actual_binding) = &op.kind {
                                found |= op.site == duty.site && actual_binding == binding;
                            }
                            Ok(())
                        })
                        .unwrap();
                    }
                    assert!(found);
                }
                DutyKind::Cleanup => assert!(expected_duties(recipe).contains(duty)),
                DutyKind::CacheDrop { .. } => {
                    panic!("partial-return drops do not belong to ordinary source paths");
                }
            }
        }
    }

    #[derive(Debug, Eq, PartialEq)]
    enum CoverageGap {
        MissingPath,
        UnexpectedPath,
        MissingDuty,
    }

    enum SourceTask<'a> {
        Enter(usize, ActivePath),
        Visit(&'a Op, ActivePath),
    }

    fn serial_tasks<'a>(pending: &mut Vec<SourceTask<'a>>, steps: &'a [Op], path: &ActivePath) {
        for step in steps.iter().rev() {
            pending.push(SourceTask::Visit(step, path.clone()));
        }
    }

    fn with_duty(path: &ActivePath, duty: StackDuty) -> ActivePath {
        let mut result = path.clone();
        result.duties.push(duty);
        result
    }

    fn callback_tasks<'a>(
        pending: &mut Vec<SourceTask<'a>>,
        op: &'a Op,
        path: &ActivePath,
        required: &mut Vec<ActivePath>,
    ) {
        let (Kind::Iterate {
            protocol,
            callee,
            parameters,
            body,
            evaluation,
            ..
        }
        | Kind::Callback {
            protocol,
            callee,
            parameters,
            body,
            evaluation,
            ..
        }) = &op.kind
        else {
            panic!("callback oracle receives a callback/loop node");
        };
        let protocol_path = with_duty(
            path,
            StackDuty {
                site: op.site.clone(),
                kind: DutyKind::Primitive(*protocol, callee.clone()),
            },
        );
        required.push(protocol_path.clone());
        let mut body_path = path.clone();
        if matches!(&op.kind, Kind::Callback { .. }) || callee == "Iterator::all" {
            body_path = protocol_path;
            body_path.frames.push(FrameKey::Callback(op.site.clone()));
            body_path.calls.push(op.site.clone());
            required.push(body_path.clone());
        }
        if parameters.iter().any(model::needs_cleanup) {
            required.push(with_duty(
                &body_path,
                StackDuty {
                    site: op.site.clone(),
                    kind: DutyKind::Cleanup,
                },
            ));
        }
        pending.push(SourceTask::Visit(body, body_path));
        pending.push(SourceTask::Visit(evaluation, path.clone()));
    }

    fn operation_tasks<'a>(
        pending: &mut Vec<SourceTask<'a>>,
        op: &'a Op,
        path: &ActivePath,
        required: &mut Vec<ActivePath>,
    ) {
        if matches!(&op.kind, Kind::Iterate { .. } | Kind::Callback { .. }) {
            callback_tasks(pending, op, path, required);
            return;
        }
        let mut local_duties = Vec::new();
        record_duties(op, &mut local_duties);
        for duty in &local_duties {
            required.push(with_duty(path, duty.clone()));
        }
        if let Kind::Call {
            target, evaluation, ..
        } = &op.kind
        {
            assert!(!path.frames.contains(&FrameKey::Function(*target)));
            let mut entered = path.clone();
            entered.frames.push(FrameKey::Function(*target));
            entered.calls.push(op.site.clone());
            pending.push(SourceTask::Enter(*target, entered));
            serial_tasks(pending, evaluation, path);
        } else if let Kind::Primitive {
            arguments,
            source_calls,
            ..
        } = &op.kind
        {
            assert_eq!(local_duties.len(), 1);
            let inside = with_duty(path, local_duties.remove(0));
            serial_tasks(pending, source_calls, &inside);
            serial_tasks(pending, arguments, path);
        } else if let Kind::Scope { steps, .. }
        | Kind::Evaluate(_, steps)
        | Kind::ScalarTest(_, steps)
        | Kind::ShortCircuit(_, steps) = &op.kind
        {
            serial_tasks(pending, steps, path);
        } else if let Kind::Bind { value, .. } | Kind::Exit(_, Some(value)) = &op.kind {
            pending.push(SourceTask::Visit(value, path.clone()));
        } else if let Kind::Choice { selector, arms } = &op.kind {
            for arm in arms.iter().rev() {
                pending.push(SourceTask::Visit(&arm.body, path.clone()));
                if let Some(guard) = &arm.guard {
                    pending.push(SourceTask::Visit(guard, path.clone()));
                }
            }
            pending.push(SourceTask::Visit(selector, path.clone()));
        } else if let Kind::Construct { fields, .. } = &op.kind {
            for (_, value) in fields.iter().rev() {
                pending.push(SourceTask::Visit(value, path.clone()));
            }
        } else {
            assert!(matches!(
                &op.kind,
                Kind::Value(_) | Kind::Service(_) | Kind::Exit(_, None)
            ));
        }
    }

    // Independent test oracle over the authenticated Recipe, never the stub
    // deriver and never another AST parser/runtime-cost model. Preserve every
    // entry/duty context, including identical callees at distinct source sites.
    fn required_paths(recipe: &Recipe) -> Vec<ActivePath> {
        let mut pending = Vec::new();
        for root in recipe.roots.iter().rev() {
            pending.push(SourceTask::Enter(
                *root,
                ActivePath {
                    frames: vec![FrameKey::Function(*root)],
                    calls: vec![],
                    duties: vec![],
                },
            ));
        }
        let mut required = Vec::new();
        while let Some(task) = pending.pop() {
            match task {
                SourceTask::Enter(id, path) => {
                    let row = recipe.functions.get(&id).expect("source oracle callee");
                    required.push(path.clone());
                    pending.push(SourceTask::Visit(&row.body, path));
                }
                SourceTask::Visit(op, path) => {
                    operation_tasks(&mut pending, op, &path, &mut required);
                }
            }
        }
        required
    }

    fn check_coverage(recipe: &Recipe, shape: &StackShape) -> Result<(), CoverageGap> {
        if expected_duties(recipe)
            .iter()
            .any(|duty| !shape.duties.contains(duty))
        {
            return Err(CoverageGap::MissingDuty);
        }
        let mut remaining = required_paths(recipe);
        for path in &shape.paths {
            let Some(index) = remaining.iter().position(|expected| expected == path) else {
                return Err(CoverageGap::UnexpectedPath);
            };
            remaining.remove(index);
        }
        if !remaining.is_empty() {
            return Err(CoverageGap::MissingPath);
        }
        Ok(())
    }

    fn assert_inventory(recipe: &Recipe, shape: &StackShape) {
        assert_eq!(shape.roots, recipe.roots);
        assert_eq!(shape.calls, expected_calls(recipe));
        assert_duties(recipe, &shape.duties);
        let keys: Vec<_> = shape.frames.iter().map(|slot| slot.key.clone()).collect();
        assert_eq!(keys, expected_frames(recipe));
        assert!(shape.frames.iter().all(|slot| slot.bytes.is_none()));
        assert_eq!(check_coverage(recipe, shape), Ok(()));
        for path in &shape.paths {
            assert!(!path.frames.is_empty());
            assert_eq!(path.frames.len().checked_sub(1), Some(path.calls.len()));
            assert!(path.frames.iter().all(|key| keys.contains(key)));
            assert!(path.duties.iter().all(|duty| shape.duties.contains(duty)));
            for (key, site) in path.frames.iter().skip(1).zip(&path.calls) {
                match key {
                    FrameKey::Function(target) => assert!(shape.calls.contains(&CallEdge {
                        site: site.clone(),
                        target: *target,
                    })),
                    FrameKey::Callback(callback) => assert_eq!(callback, site),
                }
            }
        }
        for root in &recipe.roots {
            assert!(shape.paths.contains(&ActivePath {
                frames: vec![FrameKey::Function(*root)],
                calls: Vec::new(),
                duties: Vec::new(),
            }));
        }
    }

    fn assert_actual_roots(graph: &Value, marker: &str, recipe: &Recipe) {
        let edges = graph
            .get("auxiliary")
            .and_then(|row| row.get("dispatch_edges"))
            .and_then(Value::as_array)
            .unwrap();
        let mut expected = Vec::new();
        for (role, method) in [
            ("is-valid-with-call-cache", "is_valid"),
            ("validation-call-cache-factory", "new_search_cache"),
        ] {
            assert_eq!(
                edges
                    .iter()
                    .filter(|row| {
                        row.get("from").and_then(Value::as_str) == Some("validate_native")
                            && row.get("to").and_then(Value::as_str) == Some(marker)
                            && row.get("role").and_then(Value::as_str) == Some(role)
                    })
                    .count(),
                1
            );
            expected.push(function(recipe, &format!("{marker}::{method}")));
        }
        assert_eq!(recipe.roots, expected);
    }

    fn changed_seed(seed: &CapturedSeed) -> CapturedSeed {
        CapturedSeed {
            identity_sha256: "fake_other_stack_capture".to_owned(),
            manifest_bytes: seed.manifest_bytes.clone(),
            rust: seed.rust.clone(),
            build_root: seed.build_root.clone(),
            out_dir: seed.out_dir.clone(),
            snapshots: seed.snapshots.clone(),
        }
    }

    fn expected_partial_cleanup(recipe: &Recipe, marker: &str) -> Vec<PartialCleanupPath> {
        let outer = function(recipe, &format!("{marker}::new_search_cache"));
        let factory_calls = expected_calls(recipe)
            .into_iter()
            .filter(|edge| {
                edge.site.function == outer
                    && recipe.functions[&edge.target]
                        .identity
                        .ends_with("::new_search_cache")
            })
            .collect::<Vec<_>>();
        assert_eq!(factory_calls.len(), 1);
        let edge = &factory_calls[0];
        let inner = &recipe.functions[&edge.target];
        let Ty::Option(cache) = &inner.result else {
            panic!("source cache factory returns Option");
        };
        assert!(matches!(cache.as_ref(), Ty::Cache(_)));
        let mut constructions = Vec::new();
        model::walk(&inner.body, &mut |op| {
            if let Kind::Construct { fields, .. } = &op.kind
                && op.value.ty == **cache
            {
                constructions.push(fields.clone());
            }
            Ok(())
        })
        .unwrap();
        assert_eq!(constructions.len(), 1);
        let fields = &constructions[0];
        fields
            .iter()
            .enumerate()
            .map(|(index, (_, value))| {
                let mut exits = Vec::new();
                model::walk(value, &mut |op| {
                    if matches!(&op.kind, Kind::Exit(Exit::TryNone(target), _) if *target == inner.body.site) {
                        exits.push(op.site.clone());
                    }
                    Ok(())
                }).unwrap();
                assert_eq!(exits.len(), 1);
                let frames = vec![FrameKey::Function(outer), FrameKey::Function(edge.target)];
                let calls = vec![edge.site.clone()];
                let cache_drops = fields[..index]
                    .iter()
                    .map(|(field, initializer)| {
                        assert!(matches!(
                            &initializer.kind,
                            Kind::Primitive { lemma: Primitive::CacheConstruction, callee, .. }
                                if callee == "Regex::create_cache"
                        ));
                        let model::Origin::Static(program) = &initializer.value.origin else {
                            panic!("prior initialized field retains its source program");
                        };
                        ActivePath {
                            frames: frames.clone(),
                            calls: calls.clone(),
                            duties: vec![StackDuty {
                                site: initializer.site.clone(),
                                kind: DutyKind::CacheDrop {
                                    field: field.clone(),
                                    program: program.clone(),
                                },
                            }],
                        }
                    })
                    .collect();
                PartialCleanupPath {
                    initializer: value.site.clone(),
                    early_return: exits[0].clone(),
                    path: ActivePath {
                        frames,
                        calls,
                        duties: vec![],
                    },
                    initialized_fields: fields[..index].iter().map(|(name, _)| name.clone()).collect(),
                    cache_drops,
                }
            })
            .collect()
    }

    fn assert_partial_cleanup_controls(
        recipe: &Recipe,
        shape: &StackShape,
        schedule: &OwnerSchedule,
        expected: &[PartialCleanupPath],
    ) {
        assert_eq!(
            partial_cleanup_paths(recipe, shape, schedule).as_deref(),
            Ok(expected)
        );
        for row in expected {
            let index = shape
                .paths
                .iter()
                .position(|path| {
                    path.duties.iter().any(|duty| {
                        duty.site == row.initializer
                            && matches!(
                                &duty.kind,
                                DutyKind::Primitive(Primitive::CacheConstruction, _)
                            )
                    })
                })
                .unwrap();
            let mut missing = shape.clone();
            missing.paths.remove(index);
            assert_eq!(
                partial_cleanup_paths(recipe, &missing, schedule),
                Err(Refusal::PartialCleanup)
            );
            let mut duplicate = shape.clone();
            duplicate.paths.push(shape.paths[index].clone());
            assert_eq!(
                partial_cleanup_paths(recipe, &duplicate, schedule),
                Err(Refusal::PartialCleanup)
            );
            let mut detached = shape.clone();
            detached.paths[index].frames.remove(0);
            assert_eq!(
                partial_cleanup_paths(recipe, &detached, schedule),
                Err(Refusal::PartialCleanup)
            );
            let mut wrong_call = shape.clone();
            wrong_call.paths[index].calls.clear();
            assert_eq!(
                partial_cleanup_paths(recipe, &wrong_call, schedule),
                Err(Refusal::PartialCleanup)
            );
            let mut wrong_owner = shape.clone();
            wrong_owner.paths[index].duties[0].site.function = recipe.functions.len();
            assert_eq!(
                partial_cleanup_paths(recipe, &wrong_owner, schedule),
                Err(Refusal::PartialCleanup)
            );
            let mut wrong_phase = shape.clone();
            wrong_phase.paths[index].duties[0].kind = DutyKind::Cleanup;
            assert_eq!(
                partial_cleanup_paths(recipe, &wrong_phase, schedule),
                Err(Refusal::PartialCleanup)
            );
            let mut retained = shape.clone();
            retained.paths[index].duties.push(StackDuty {
                site: row.early_return.clone(),
                kind: DutyKind::Cleanup,
            });
            assert_eq!(
                partial_cleanup_paths(recipe, &retained, schedule),
                Err(Refusal::PartialCleanup)
            );
        }
    }

    #[test]
    fn actual_stack_roots_and_call_sites_match_the_capture() {
        let (guarded, dispatch, input_stack) =
            with_current_descriptor(|seed, descriptor, _dependencies| {
                let view = descriptor.validation_view().unwrap();
                assert_eq!(view.check_handoff(view.assignments()), Ok(()));
                let declarations = view
                    .graph()
                    .get("declarations")
                    .and_then(Value::as_array)
                    .unwrap();
                assert!(!declarations.is_empty());
                let checked_result = check_sources(seed, view);
                assert_eq!(
                    checked_result.as_ref().map(|data| data.analyses().len()),
                    Ok(declarations.len())
                );
                let checked = checked_result.unwrap();
                assert_eq!(checked.recheck(view), Ok(()));
                let mut owners = BTreeSet::new();
                let mut no_cache = 0_usize;
                for analysis in checked.analyses() {
                    assert!(owners.insert(analysis.owner.as_str()));
                    let declaration = declarations
                        .iter()
                        .find(|row| {
                            row.get("owner").and_then(Value::as_str)
                                == Some(analysis.owner.as_str())
                        })
                        .unwrap();
                    assert_eq!(
                        declaration.get("marker").and_then(Value::as_str),
                        Some(analysis.marker.as_str())
                    );
                    let recipe = analysis.operations.recipe();
                    assert!(!recipe.functions.is_empty());
                    assert_actual_roots(view.graph(), &analysis.marker, recipe);
                    assert_dependency_boundary_refusal(analysis, view.graph());
                    if declaration
                        .get("programs")
                        .and_then(Value::as_array)
                        .unwrap()
                        .is_empty()
                    {
                        no_cache = no_cache.checked_add(1).unwrap();
                        assert!(recipe.initialization.values().all(Vec::is_empty));
                    }
                }
                assert_eq!(owners.len(), declarations.len());
                assert!(no_cache > 0);
                assert_eq!(
                    check_sources(&changed_seed(seed), view).map(|data| data.analyses().len()),
                    Err(handoff::Refusal::Binding)
                );
                assert_eq!(checked.recheck(view), Ok(()));
                assert_actual_partial_cleanup(checked.analyses(), declarations, view.graph());
                assert_eq!(checked.recheck(view), Ok(()));
                assert_generated_stack_composition(checked.analyses(), view.graph());
                assert_eq!(checked.recheck(view), Ok(()));
                let input_source = assert_actual_input_stack(seed, view);
                assert_eq!(checked.recheck(view), Ok(()));
                super::native_budget::assert_current(seed, view);
                assert_eq!(checked.recheck(view), Ok(()));
                let dispatch = collect_dispatch_controls(&checked, view);
                assert_eq!(checked.recheck(view), Ok(()));
                Ok((
                    current_guard_count(checked.analyses()),
                    dispatch,
                    input_source,
                ))
            })
            .unwrap();
        // Check owned census DATA only after the source and outer capture close.
        assert_eq!(guarded, 0, "patched current generated guard census");
        assert_dispatch_controls(dispatch);
        let input_formula = input_stack
            .symbolic_formula()
            .expect("actual matched input contract must produce symbolic DATA");
        assert_input_symbolic_literal_paths(&input_formula);
    }

    #[test]
    fn dependency_stack_slots_distinguish_operations_at_a_shared_source_site() {
        let site = Site {
            function: 0,
            lexical: vec![1],
        };
        let callees = [
            "std::collections::HashMap::new",
            "std::collections::HashMap::default",
            "std::hash::RandomState::default",
        ];
        let mut data = GeneratedStackData {
            shape: StackShape {
                roots: vec![0],
                frames: Vec::new(),
                calls: Vec::new(),
                paths: Vec::new(),
                duties: callees
                    .iter()
                    .map(|callee| StackDuty {
                        site: site.clone(),
                        kind: DutyKind::Primitive(
                            Primitive::StateMapConstruction,
                            (*callee).to_owned(),
                        ),
                    })
                    .collect(),
            },
            partial_cleanup: Vec::new(),
            unwind_cleanup: Vec::new(),
        };
        let boundaries = data.source_dependency_stack_boundaries().unwrap();
        assert_eq!(boundaries.len(), 3);
        for (boundary, callee) in boundaries.iter().zip(callees) {
            assert_eq!(boundary.site, site);
            assert_eq!(boundary.phase, SourceDependencyPhase::Operation);
            assert_eq!(
                boundary.operation,
                SourceDependencyOperation::Primitive {
                    primitive: Primitive::StateMapConstruction,
                    callee: callee.to_owned(),
                }
            );
        }
        for index in 0..3 {
            let duplicate = data.shape.duties[index].clone();
            data.shape.duties.push(duplicate.clone());
            assert_eq!(
                data.source_dependency_stack_boundaries(),
                Err(Refusal::DuplicateDependencyBoundary)
            );
            assert_eq!(data.shape.duties.pop(), Some(duplicate));
        }
        assert_eq!(data.source_dependency_stack_boundaries(), Ok(boundaries));
    }

    fn assert_dependency_boundary_refusal(analysis: &OwnerAnalysis, graph: &Value) {
        let schedule = owner_schedule_data(
            analysis.operations.recipe(),
            graph,
            &analysis.owner,
            &analysis.marker,
        )
        .unwrap_or_else(|error| panic!("source owner schedule: {error:?}"));
        let source = generated_stack_data(analysis.operations.recipe(), &schedule)
            .unwrap_or_else(|error| panic!("source generated stack: {error:?}"));
        assert!(
            !source
                .source_dependency_stack_boundaries()
                .expect("unique source dependency boundaries")
                .is_empty()
        );

        let mut duplicate = source.clone();
        let Some(duty) = duplicate
            .shape
            .duties
            .iter()
            .find(|duty| !matches!(&duty.kind, DutyKind::Cleanup))
            .cloned()
        else {
            panic!("the generated owner has a dependency stack boundary");
        };
        duplicate.shape.duties.push(duty);
        assert_eq!(
            duplicate.source_dependency_stack_boundaries(),
            Err(Refusal::DuplicateDependencyBoundary),
            "one source site/phase cannot fund duplicate dependency slots"
        );
    }

    struct DispatchControl {
        name: String,
        actual: Result<super::GeneratedDispatchStackData, super::DispatchRefusal>,
        expected: Result<super::GeneratedDispatchStackData, super::DispatchRefusal>,
    }

    #[derive(Clone, Copy, Debug)]
    enum DispatchEdit {
        MissingDispatcher,
        DuplicateDispatcher,
        EmptyDispatcher,
        WrongArmOwner,
        MissingCacheTry,
        LeakedCache,
        MissingOwner,
        MissingFactory,
        MissingValidation,
        FactoryResult,
    }

    fn expected_dispatch(
        analysis: &OwnerAnalysis,
        graph: &Value,
        schedule: &OwnerSchedule,
    ) -> super::GeneratedDispatchStackData {
        use super::{DispatchCall, GeneratedDispatchStackData};
        use crate::schema_validation::operations::source_syntax::{OriginalCall, tokens};

        let retention = graph["auxiliary"]["roots"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| {
                row["kind"] == "inline-retention-row"
                    && row["details"]["owner"] == analysis.owner
                    && row["details"]["marker"] == analysis.marker
            })
            .unwrap();
        let ordinal: usize = retention["details"]["entry"]
            .as_str()
            .unwrap()
            .strip_prefix("STAGED_VALIDATOR_")
            .unwrap()
            .parse()
            .unwrap();
        let marker: syn::Ident = syn::parse_str(&analysis.marker).unwrap();
        let factory: syn::Expr = syn::parse_quote!(#marker::new_search_cache());
        let factory_name: syn::Expr = syn::parse_quote!(#marker::new_search_cache);
        let validation: syn::Expr = syn::parse_quote!(#marker::is_valid(value, &mut cache));
        let validation_name: syn::Expr = syn::parse_quote!(#marker::is_valid);
        let cache: syn::Expr = syn::parse_quote!(&mut cache);
        let forwarding_source: syn::ItemFn = syn::parse_quote! {
            fn validate_native(owner: &str, value: &Value) -> Option<bool> {
                generated::validate_native(owner, value)
            }
        };
        let forwarding_calls = super::operations::source_syntax::original_calls(
            "validate_native",
            &forwarding_source.block,
        );
        let [forwarding] = forwarding_calls.as_slice() else {
            panic!("fixture has one staging forwarding call");
        };
        let (factory_root, validation_root) = schedule.roots();
        let base_ordinal = ordinal
            .checked_mul(3)
            .expect("fixture owner ordinal fits the original call census");
        let mut release_roster = graph["declarations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| {
                (
                    row["owner"].as_str().unwrap().to_owned(),
                    row["marker"].as_str().unwrap().to_owned(),
                )
            })
            .collect::<Vec<_>>();
        release_roster.sort();
        GeneratedDispatchStackData {
            owner: analysis.owner.clone(),
            marker: analysis.marker.clone(),
            dispatcher: "validate_native".into(),
            forwarding: forwarding.clone(),
            frame: None,
            calls: [
                DispatchCall {
                    source: OriginalCall {
                        function: "validate_native".into(),
                        ordinal: base_ordinal,
                        expression: tokens(&factory),
                        callee: tokens(&factory_name),
                        receiver: None,
                        arguments: Vec::new(),
                    },
                    generated_root: factory_root,
                },
                DispatchCall {
                    source: OriginalCall {
                        function: "validate_native".into(),
                        ordinal: base_ordinal
                            .checked_add(2)
                            .expect("fixture validation call follows its cache factory"),
                        expression: tokens(&validation),
                        callee: tokens(&validation_name),
                        receiver: None,
                        arguments: vec!["value".into(), tokens(&cache)],
                    },
                    generated_root: validation_root,
                },
            ],
            release_roster,
        }
    }

    fn edit_dispatch(
        edit: DispatchEdit,
        analysis: &OwnerAnalysis,
        graph: &mut Value,
        auxiliary: &mut Vec<syn::Item>,
        recipe: &mut Recipe,
        roots: (usize, usize),
    ) {
        match edit {
            DispatchEdit::MissingDispatcher
            | DispatchEdit::DuplicateDispatcher
            | DispatchEdit::EmptyDispatcher
            | DispatchEdit::WrongArmOwner
            | DispatchEdit::MissingCacheTry
            | DispatchEdit::LeakedCache => {
                edit_dispatcher_source(edit, analysis, auxiliary);
            }
            DispatchEdit::MissingOwner => graph["declarations"]
                .as_array_mut()
                .unwrap()
                .retain(|row| row["owner"] != analysis.owner),
            DispatchEdit::MissingFactory => {
                recipe.functions.remove(&roots.0).unwrap();
            }
            DispatchEdit::MissingValidation => {
                recipe.functions.remove(&roots.1).unwrap();
            }
            DispatchEdit::FactoryResult => {
                recipe.functions.get_mut(&roots.0).unwrap().result = Ty::Bool;
            }
        }
    }

    fn edit_dispatcher_source(
        edit: DispatchEdit,
        analysis: &OwnerAnalysis,
        auxiliary: &mut Vec<syn::Item>,
    ) {
        match edit {
            DispatchEdit::MissingDispatcher => auxiliary.retain(|item| {
                !matches!(item, syn::Item::Fn(function) if function.sig.ident == "validate_native")
            }),
            DispatchEdit::DuplicateDispatcher => {
                let function = auxiliary.iter().find(|item| {
                    matches!(item, syn::Item::Fn(function) if function.sig.ident == "validate_native")
                }).unwrap().clone();
                auxiliary.push(function);
            }
            DispatchEdit::EmptyDispatcher => {
                for item in auxiliary {
                    if let syn::Item::Fn(function) = item
                        && function.sig.ident == "validate_native"
                    {
                        *function.block = syn::parse_quote!({ None });
                    }
                }
            }
            DispatchEdit::WrongArmOwner => {
                for item in auxiliary {
                    let syn::Item::Fn(function) = item else {
                        continue;
                    };
                    if function.sig.ident != "validate_native" {
                        continue;
                    }
                    let Some(syn::Stmt::Expr(syn::Expr::Match(dispatch), None)) =
                        function.block.stmts.first_mut()
                    else {
                        continue;
                    };
                    let Some(arm) = dispatch.arms.first_mut() else {
                        continue;
                    };
                    arm.pat = syn::parse_quote!("fake_unrecognized_owner");
                    break;
                }
            }
            DispatchEdit::MissingCacheTry => {
                for item in auxiliary {
                    let syn::Item::Fn(function) = item else {
                        continue;
                    };
                    if function.sig.ident != "validate_native" {
                        continue;
                    }
                    let Some(syn::Stmt::Expr(syn::Expr::Match(dispatch), None)) =
                        function.block.stmts.first_mut()
                    else {
                        continue;
                    };
                    let Some(syn::Expr::Block(block)) =
                        dispatch.arms.first_mut().map(|arm| arm.body.as_mut())
                    else {
                        continue;
                    };
                    let Some(syn::Stmt::Local(local)) = block.block.stmts.first_mut() else {
                        continue;
                    };
                    let Some(initializer) = local.init.as_mut() else {
                        continue;
                    };
                    let syn::Expr::Try(attempt) = initializer.expr.as_ref() else {
                        continue;
                    };
                    initializer.expr = attempt.expr.clone();
                    break;
                }
            }
            DispatchEdit::LeakedCache => leak_dispatch_cache(analysis, auxiliary),
            DispatchEdit::MissingOwner
            | DispatchEdit::MissingFactory
            | DispatchEdit::MissingValidation
            | DispatchEdit::FactoryResult => {}
        }
    }

    fn leak_dispatch_cache(analysis: &OwnerAnalysis, auxiliary: &mut [syn::Item]) {
        use super::dispatch_arm_owner;

        for item in auxiliary {
            let syn::Item::Fn(function) = item else {
                continue;
            };
            if function.sig.ident != "validate_native" {
                continue;
            }
            let Some(syn::Stmt::Expr(syn::Expr::Match(dispatch), None)) =
                function.block.stmts.first_mut()
            else {
                continue;
            };
            let Some(arm) = dispatch
                .arms
                .iter_mut()
                .find(|arm| dispatch_arm_owner(arm).as_deref() == Ok(analysis.owner.as_str()))
            else {
                continue;
            };
            let syn::Expr::Block(block) = arm.body.as_mut() else {
                continue;
            };
            block
                .block
                .stmts
                .insert(1, syn::parse_quote!(std::mem::forget(cache);));
            break;
        }
    }

    fn collect_dispatch_controls(
        checked: &CheckedBodies<'_, OwnerAnalysis>,
        view: ValidationView<'_>,
    ) -> (usize, Vec<DispatchControl>) {
        use super::{DispatchRefusal, generated_dispatch_stack_data};

        let mut controls = Vec::new();
        for analysis in checked.analyses() {
            let recipe = analysis.operations.recipe();
            let schedule =
                owner_schedule_data(recipe, view.graph(), &analysis.owner, &analysis.marker)
                    .unwrap();
            let forwarding_source: syn::ItemFn = syn::parse_quote! {
                fn validate_native(owner: &str, value: &Value) -> Option<bool> {
                    generated::validate_native(owner, value)
                }
            };
            let forwarding_calls = super::operations::source_syntax::original_calls(
                "validate_native",
                &forwarding_source.block,
            );
            let [forwarding] = forwarding_calls.as_slice() else {
                panic!("fixture has one staging forwarding call");
            };
            let derive = |candidate_recipe: &Recipe,
                          graph: &Value,
                          auxiliary: &[syn::Item],
                          candidate_forwarding: &OriginalCall| {
                generated_dispatch_stack_data(
                    candidate_recipe,
                    &schedule,
                    graph,
                    &analysis.owner,
                    &analysis.marker,
                    candidate_forwarding,
                    auxiliary,
                )
            };
            let normal = || derive(recipe, view.graph(), checked.auxiliary(), forwarding);
            controls.push(DispatchControl {
                name: format!("{}: normal", analysis.owner),
                actual: normal(),
                expected: Ok(expected_dispatch(analysis, view.graph(), &schedule)),
            });
            let original_declarations = view.graph()["declarations"].as_array().unwrap();
            assert!(
                original_declarations.len() > 1,
                "declaration order probe needs distinct rows"
            );
            let mut reordered_graph = view.graph().clone();
            let declarations = reordered_graph["declarations"].as_array_mut().unwrap();
            declarations.reverse();
            assert_ne!(&*declarations, original_declarations);
            controls.push(DispatchControl {
                name: format!("{}: declaration order before", analysis.owner),
                actual: normal(),
                expected: Ok(expected_dispatch(analysis, view.graph(), &schedule)),
            });
            controls.push(DispatchControl {
                name: format!("{}: declaration order reversed", analysis.owner),
                actual: derive(recipe, &reordered_graph, checked.auxiliary(), forwarding),
                expected: Ok(expected_dispatch(analysis, view.graph(), &schedule)),
            });
            controls.push(DispatchControl {
                name: format!("{}: declaration order restored", analysis.owner),
                actual: normal(),
                expected: Ok(expected_dispatch(analysis, view.graph(), &schedule)),
            });
            let mut changed_forwarding = forwarding.clone();
            changed_forwarding.arguments[0] = "fake_owner".to_owned();
            controls.push(DispatchControl {
                name: format!("{}: call-shape before", analysis.owner),
                actual: normal(),
                expected: Ok(expected_dispatch(analysis, view.graph(), &schedule)),
            });
            controls.push(DispatchControl {
                name: format!("{}: call-shape changed", analysis.owner),
                actual: derive(
                    recipe,
                    view.graph(),
                    checked.auxiliary(),
                    &changed_forwarding,
                ),
                expected: Err(DispatchRefusal::CallShape),
            });
            controls.push(DispatchControl {
                name: format!("{}: call-shape restored", analysis.owner),
                actual: normal(),
                expected: Ok(expected_dispatch(analysis, view.graph(), &schedule)),
            });
            append_dispatch_edit_controls(
                &mut controls,
                checked,
                view,
                analysis,
                &schedule,
                forwarding,
            );
        }
        (checked.analyses().len(), controls)
    }

    fn append_dispatch_edit_controls(
        controls: &mut Vec<DispatchControl>,
        checked: &CheckedBodies<'_, OwnerAnalysis>,
        view: ValidationView<'_>,
        analysis: &OwnerAnalysis,
        schedule: &super::OwnerSchedule,
        forwarding: &OriginalCall,
    ) {
        use super::DispatchRefusal;

        let recipe = analysis.operations.recipe();
        let derive = |candidate_recipe: &Recipe,
                      graph: &Value,
                      auxiliary: &[syn::Item],
                      candidate_forwarding: &OriginalCall| {
            super::generated_dispatch_stack_data(
                candidate_recipe,
                schedule,
                graph,
                &analysis.owner,
                &analysis.marker,
                candidate_forwarding,
                auxiliary,
            )
        };
        let normal = || derive(recipe, view.graph(), checked.auxiliary(), forwarding);
        for (edit, refusal) in [
            (
                DispatchEdit::MissingDispatcher,
                DispatchRefusal::MissingDispatcher,
            ),
            (
                DispatchEdit::DuplicateDispatcher,
                DispatchRefusal::DuplicateDispatcher,
            ),
            (DispatchEdit::EmptyDispatcher, DispatchRefusal::MatchShape),
            (DispatchEdit::WrongArmOwner, DispatchRefusal::ArmShape),
            (DispatchEdit::MissingCacheTry, DispatchRefusal::ArmShape),
            (DispatchEdit::LeakedCache, DispatchRefusal::ArmShape),
            (DispatchEdit::MissingOwner, DispatchRefusal::Owner),
            (DispatchEdit::MissingFactory, DispatchRefusal::Root),
            (DispatchEdit::MissingValidation, DispatchRefusal::Root),
            (DispatchEdit::FactoryResult, DispatchRefusal::Lifecycle),
        ] {
            controls.push(DispatchControl {
                name: format!("{}: {edit:?} before", analysis.owner),
                actual: normal(),
                expected: Ok(expected_dispatch(analysis, view.graph(), schedule)),
            });
            let mut changed_graph = view.graph().clone();
            let mut changed_auxiliary = checked.auxiliary().to_vec();
            let mut changed_recipe = recipe.clone();
            edit_dispatch(
                edit,
                analysis,
                &mut changed_graph,
                &mut changed_auxiliary,
                &mut changed_recipe,
                schedule.roots(),
            );
            controls.push(DispatchControl {
                name: format!("{}: {edit:?} changed", analysis.owner),
                actual: derive(
                    &changed_recipe,
                    &changed_graph,
                    &changed_auxiliary,
                    forwarding,
                ),
                expected: Err(refusal),
            });
            controls.push(DispatchControl {
                name: format!("{}: {edit:?} restored", analysis.owner),
                actual: normal(),
                expected: Ok(expected_dispatch(analysis, view.graph(), schedule)),
            });
        }
    }

    fn assert_dispatch_controls((owners, controls): (usize, Vec<DispatchControl>)) {
        assert!(owners > 0);
        assert_eq!(
            controls.len(),
            owners
                .checked_mul(37)
                .expect("fixture owner count fits its named controls"),
            "all owner/branch controls must execute"
        );
        let names = controls
            .iter()
            .map(|row| row.name.as_str())
            .collect::<BTreeSet<_>>();
        assert_eq!(names.len(), controls.len());
        let failures = controls
            .iter()
            .filter(|row| row.actual != row.expected)
            .map(|row| (&row.name, &row.actual, &row.expected))
            .collect::<Vec<_>>();
        assert!(
            failures.is_empty(),
            "dispatch source/lifetime controls failed: {failures:?}"
        );
    }

    fn assert_generated_stack_composition(analyses: &[OwnerAnalysis], graph: &Value) {
        let mut outcomes = Vec::new();
        for analysis in analyses {
            let recipe = analysis.operations.recipe();
            let schedule =
                owner_schedule_data(recipe, graph, &analysis.owner, &analysis.marker).unwrap();
            let expected = GeneratedStackData {
                shape: analysis.shape.as_ref().unwrap().clone(),
                partial_cleanup: analysis.partial_cleanup.as_ref().unwrap().clone(),
                unwind_cleanup: analysis.unwind_cleanup.as_ref().unwrap().clone(),
            };
            let actual = generated_stack_data(recipe, &schedule);
            let (factory, validation) = schedule.roots();
            assert_ne!(factory, validation);
            let mut missing = recipe.clone();
            assert!(missing.functions.remove(&validation).is_some());
            let mut recursive = recipe.clone();
            recursive.functions.get_mut(&factory).unwrap().body.kind = Kind::Call {
                target: factory,
                arguments: Vec::new(),
                evaluation: Vec::new(),
            };
            outcomes.push((
                analysis.owner.as_str(),
                actual == Ok(expected),
                generated_stack_data(&missing, &schedule)
                    == Err(Refusal::MissingCallee(validation)),
                generated_stack_data(&recursive, &schedule) == Err(Refusal::Cycle(factory)),
            ));
            let mut retained = actual.unwrap();
            assert!(retained.target_frames_unavailable());
            for index in 0..retained.shape.frames.len() {
                assert_eq!(retained.shape.frames[index].bytes, None);
                retained.shape.frames[index].bytes = Some(FrameBytes(17));
                assert!(!retained.target_frames_unavailable());
                retained.shape.frames[index].bytes = None;
            }
            assert!(retained.target_frames_unavailable());

            // Shape succeeds, but partial cleanup must precede unwind source refusal.
            let mut stale = recipe.clone();
            assert_ne!(stale.functions[&factory].result, Ty::Bool);
            stale.functions.get_mut(&factory).unwrap().result = Ty::Bool;
            let stale_shape = derive_shape(&stale).unwrap();
            assert_eq!(
                partial_cleanup_paths(&stale, &stale_shape, &schedule),
                Err(Refusal::PartialCleanup)
            );
            assert_eq!(
                unwind_cleanup_paths(&stale, &stale_shape, &schedule),
                Err(Refusal::UnwindSource)
            );
            assert_eq!(
                generated_stack_data(&stale, &schedule),
                Err(Refusal::PartialCleanup)
            );

            // Readiness has no field prefix; its detached region reaches unwind.
            let region = &analysis
                .unwind_cleanup
                .as_ref()
                .unwrap()
                .first()
                .unwrap()
                .region;
            let mut detached = recipe.clone();
            let Kind::Scope { steps, .. } = &mut detached
                .functions
                .get_mut(&region.function)
                .unwrap()
                .body
                .kind
            else {
                panic!("the inner factory has a lexical scope");
            };
            let guard = steps.first_mut().unwrap();
            assert_eq!(guard.site, *region);
            assert_ne!(guard.site.function, validation);
            guard.site.function = validation;
            let detached_shape = derive_shape(&detached).unwrap();
            assert_eq!(
                partial_cleanup_paths(&detached, &detached_shape, &schedule).as_deref(),
                analysis.partial_cleanup.as_deref()
            );
            assert_eq!(
                unwind_cleanup_paths(&detached, &detached_shape, &schedule),
                Err(Refusal::UnwindShape)
            );
            assert_eq!(
                generated_stack_data(&detached, &schedule),
                Err(Refusal::UnwindShape)
            );
        }
        assert!(!outcomes.is_empty());
        assert!(
            outcomes
                .iter()
                .all(|(_, original, missing, cycle)| *original && *missing && *cycle),
            "generated stack composition must retain all source paths and original refusals: {outcomes:?}"
        );
    }

    fn current_guard_count(analyses: &[OwnerAnalysis]) -> usize {
        let mut guards = 0_usize;
        for analysis in analyses {
            for function in analysis.operations.recipe().functions.values() {
                model::walk(&function.body, &mut |op| {
                    if let Kind::Choice { arms, .. } = &op.kind {
                        guards = guards
                            .checked_add(arms.iter().filter(|arm| arm.guard.is_some()).count())
                            .unwrap();
                    }
                    Ok(())
                })
                .unwrap();
            }
        }
        guards
    }

    fn assert_actual_partial_cleanup(
        analyses: &[OwnerAnalysis],
        declarations: &[Value],
        graph: &Value,
    ) {
        let mut partial_paths = 0_usize;
        let mut nonempty_prefixes = 0_usize;
        let mut three_field_controls = 0_usize;
        for analysis in analyses {
            assert_eq!(
                analysis.shape.as_ref().map(|shape| &shape.roots),
                Ok(&analysis.operations.recipe().roots)
            );
            assert_inventory(
                analysis.operations.recipe(),
                analysis.shape.as_ref().unwrap(),
            );
            let expected = expected_partial_cleanup(analysis.operations.recipe(), &analysis.marker);
            assert_partial_drop_paths(&expected);
            if expected.len() == 3 {
                three_field_controls = three_field_controls.checked_add(1).unwrap();
                assert_eq!(
                    expected
                        .iter()
                        .map(|path| path.cache_drops.len())
                        .collect::<Vec<_>>(),
                    vec![0, 1, 2],
                    "each partial-return prefix retains every prior cache"
                );
            }
            assert_eq!(analysis.partial_cleanup.as_deref(), Ok(expected.as_slice()));
            let declared = declarations
                .iter()
                .find(|row| row["owner"] == analysis.owner)
                .unwrap();
            assert_eq!(
                expected.len(),
                declared["programs"].as_array().unwrap().len()
            );
            partial_paths = partial_paths.checked_add(expected.len()).unwrap();
            nonempty_prefixes = nonempty_prefixes
                .checked_add(
                    expected
                        .iter()
                        .filter(|row| !row.initialized_fields.is_empty())
                        .count(),
                )
                .unwrap();
            let schedule = owner_schedule_data(
                analysis.operations.recipe(),
                graph,
                &analysis.owner,
                &analysis.marker,
            )
            .unwrap();
            assert_partial_cleanup_controls(
                analysis.operations.recipe(),
                analysis.shape.as_ref().unwrap(),
                &schedule,
                &expected,
            );
            assert_actual_unwind_cleanup(analysis, &schedule, &expected);
        }
        assert!(partial_paths > 0);
        assert!(nonempty_prefixes > 0);
        assert!(
            three_field_controls > 0,
            "the zero/one/two-drop control must execute"
        );
    }

    fn expected_unwind_cleanup(
        recipe: &Recipe,
        marker: &str,
        partial: &[PartialCleanupPath],
    ) -> Vec<UnwindCleanupPath> {
        let outer = function(recipe, &format!("{marker}::new_search_cache"));
        let calls = expected_calls(recipe)
            .into_iter()
            .filter(|edge| {
                edge.site.function == outer
                    && recipe.functions[&edge.target]
                        .identity
                        .ends_with("::new_search_cache")
            })
            .collect::<Vec<_>>();
        let [edge] = calls.as_slice() else {
            panic!("one inner factory before the outer Option::map callback");
        };
        let Kind::Scope { steps, .. } = &recipe.functions[&edge.target].body.kind else {
            panic!("the original inner factory has a lexical scope");
        };
        let guard = steps.first().unwrap();
        assert!(matches!(&guard.kind, Kind::Choice { .. }));
        let retained = ActivePath {
            frames: vec![FrameKey::Function(outer), FrameKey::Function(edge.target)],
            calls: vec![edge.site.clone()],
            duties: vec![],
        };
        let mut expected = vec![UnwindCleanupPath {
            region: guard.site.clone(),
            retained,
            cache_drops: vec![],
        }];
        expected.extend(partial.iter().map(|row| UnwindCleanupPath {
            region: row.initializer.clone(),
            retained: row.path.clone(),
            cache_drops: row.cache_drops.clone(),
        }));
        expected
    }

    fn assert_actual_unwind_cleanup(
        analysis: &OwnerAnalysis,
        schedule: &OwnerSchedule,
        partial: &[PartialCleanupPath],
    ) {
        let recipe = analysis.operations.recipe();
        let shape = analysis.shape.as_ref().unwrap();
        let expected = expected_unwind_cleanup(recipe, &analysis.marker, partial);
        assert_eq!(analysis.unwind_cleanup.as_deref(), Ok(expected.as_slice()));
        assert_eq!(expected.len(), partial.len().checked_add(1).unwrap());
        assert!(
            expected[0].cache_drops.is_empty(),
            "readiness precedes all fields"
        );
        if partial.len() == 3 {
            assert_eq!(
                expected
                    .iter()
                    .map(|row| row.cache_drops.len())
                    .collect::<Vec<_>>(),
                vec![0, 0, 1, 2],
                "initial readiness and the zero/one/two completed-sibling prefixes"
            );
        }
        for row in &expected {
            assert_eq!(row.retained.frames.len(), 2);
            assert_eq!(row.retained.calls.len(), 1);
            assert!(
                row.retained.duties.is_empty(),
                "the throwing callee has unwound"
            );
            for activation in &row.cache_drops {
                assert_eq!(activation.frames, row.retained.frames);
                assert_eq!(activation.calls, row.retained.calls);
                let [duty] = activation.duties.as_slice() else {
                    panic!("sibling drops are serial, never simultaneously active");
                };
                assert!(matches!(&duty.kind, DutyKind::CacheDrop { .. }));
                assert_ne!(duty.site, row.region, "never drop the failed field");
            }
        }
        assert_unwind_refusals(recipe, shape, schedule);
    }

    fn assert_unwind_refusals(recipe: &Recipe, shape: &StackShape, schedule: &OwnerSchedule) {
        assert!(!shape.paths.is_empty());
        let mut missing = shape.clone();
        missing.paths.remove(0);
        assert_eq!(
            unwind_cleanup_paths(recipe, &missing, schedule),
            Err(Refusal::UnwindShape)
        );
        let mut duplicate = shape.clone();
        duplicate.paths.push(shape.paths[0].clone());
        assert_eq!(
            unwind_cleanup_paths(recipe, &duplicate, schedule),
            Err(Refusal::UnwindShape)
        );
        let mut detached = shape.clone();
        detached.roots.clear();
        assert_eq!(
            unwind_cleanup_paths(recipe, &detached, schedule),
            Err(Refusal::UnwindShape)
        );
        let mut retained_constructor = shape.clone();
        retained_constructor.paths[0].duties.push(StackDuty {
            site: Site {
                function: schedule.roots().0,
                lexical: vec![],
            },
            kind: DutyKind::Primitive(
                Primitive::CacheConstruction,
                "Regex::create_cache".to_owned(),
            ),
        });
        assert_eq!(
            unwind_cleanup_paths(recipe, &retained_constructor, schedule),
            Err(Refusal::UnwindShape)
        );
        let mut stale = recipe.clone();
        stale.functions.get_mut(&schedule.roots().0).unwrap().result = Ty::Bool;
        assert_eq!(
            unwind_cleanup_paths(&stale, shape, schedule),
            Err(Refusal::UnwindSource)
        );
    }

    fn assert_partial_drop_paths(expected: &[PartialCleanupPath]) {
        for (index, path) in expected.iter().enumerate() {
            assert_eq!(path.initialized_fields.len(), index);
            assert_eq!(path.cache_drops.len(), index);
            assert!(
                path.path.duties.is_empty(),
                "the failed constructor is not active"
            );
            for (field, drop) in path.initialized_fields.iter().zip(&path.cache_drops) {
                assert_eq!(drop.frames, path.path.frames);
                assert_eq!(drop.calls, path.path.calls);
                let [duty] = drop.duties.as_slice() else {
                    panic!("one active drop boundary, never a sum of sibling drops");
                };
                let DutyKind::CacheDrop {
                    field: actual,
                    program,
                } = &duty.kind
                else {
                    panic!("each initialized cache requires its own drop slot");
                };
                assert_eq!(actual, field);
                assert!(!program.is_empty());
                assert_ne!(duty.site, path.initializer, "never drop the failed field");
            }
        }
    }

    fn call_fixture() -> BodyOperations {
        classified(&syn::parse_quote! {
            fn is_valid(instance: &serde_json::Value, condition: bool) -> bool {
                leaf(true);
                if condition { outer(leaf(false)) } else { leaf(true) }
            }
            fn outer(value: bool) -> bool { leaf(value) }
            fn leaf(value: bool) -> bool { value }
        })
    }

    fn sites(recipe: &Recipe, caller: usize, target: usize) -> Vec<Site> {
        expected_calls(recipe)
            .into_iter()
            .filter(|edge| edge.site.function == caller && edge.target == target)
            .map(|edge| edge.site)
            .collect()
    }

    fn expected_shape(recipe: &Recipe, paths: Vec<ActivePath>) -> StackShape {
        StackShape {
            roots: recipe.roots.clone(),
            frames: expected_frames(recipe)
                .into_iter()
                .map(|key| FrameSlot { key, bytes: None })
                .collect(),
            calls: expected_calls(recipe),
            paths,
            duties: expected_duties(recipe),
        }
    }

    fn assert_path_guard_controls(recipe: &Recipe, original: &StackShape) {
        assert_eq!(check_coverage(recipe, original), Ok(()));
        let root = function(recipe, "is_valid");
        let outer = function(recipe, "outer");
        let leaf = function(recipe, "leaf");
        let index = original
            .paths
            .iter()
            .position(|path| {
                path.frames
                    == vec![
                        FrameKey::Function(root),
                        FrameKey::Function(outer),
                        FrameKey::Function(leaf),
                    ]
            })
            .unwrap();
        let required = original.paths[index].clone();
        assert_eq!(required.calls.len(), 2);
        let mut missing = original.clone();
        assert_eq!(missing.paths.remove(index), required);
        assert_eq!(
            check_coverage(recipe, &missing),
            Err(CoverageGap::MissingPath)
        );
        let mut wrong_caller = original.clone();
        let mutated = &mut wrong_caller.paths[index];
        assert_eq!(mutated.frames[1], FrameKey::Function(outer));
        mutated.frames[1] = FrameKey::Function(leaf);
        mutated.calls[0] = sites(recipe, root, leaf).first().unwrap().clone();
        // Both edges exist globally, but the second edge's actual caller is
        // outer, not the leaf now preceding it in the claimed active chain.
        assert_eq!(mutated.calls[1].function, outer);
        for (key, site) in mutated.frames.iter().skip(1).zip(&mutated.calls) {
            let FrameKey::Function(target) = key else {
                panic!("function-only fixture");
            };
            assert!(original.calls.contains(&CallEdge {
                site: site.clone(),
                target: *target
            }));
        }
        assert_eq!(
            check_coverage(recipe, &wrong_caller),
            Err(CoverageGap::UnexpectedPath)
        );
    }

    fn assert_duty_guard_controls(recipe: &Recipe, original: &StackShape, kind: &DutyKind) {
        assert_eq!(check_coverage(recipe, original), Ok(()));
        let index = original
            .duties
            .iter()
            .position(|duty| &duty.kind == kind)
            .unwrap();
        let required = original.duties[index].clone();
        let mut missing = original.clone();
        assert_eq!(missing.duties.remove(index), required);
        assert_eq!(
            check_coverage(recipe, &missing),
            Err(CoverageGap::MissingDuty)
        );
        let path_index = original
            .paths
            .iter()
            .position(|path| path.duties.last() == Some(&required))
            .unwrap();
        let mut unattached = original.clone();
        assert_eq!(
            unattached.paths.remove(path_index),
            original.paths[path_index]
        );
        assert_eq!(unattached.duties, original.duties);
        assert_eq!(
            check_coverage(recipe, &unattached),
            Err(CoverageGap::MissingPath)
        );
    }

    #[test]
    fn stack_paths_separate_calls_arguments_and_alternatives() {
        let operations = call_fixture();
        let recipe = operations.recipe();
        let root = function(recipe, "is_valid");
        let outer = function(recipe, "outer");
        let leaf = function(recipe, "leaf");
        let direct = sites(recipe, root, leaf);
        assert_eq!(direct.len(), 3);
        assert_ne!(direct[0], direct[1]);
        assert_ne!(direct[1], direct[2]);
        let outer_site = sites(recipe, root, outer);
        let nested_site = sites(recipe, outer, leaf);
        assert_eq!(outer_site.len(), 1);
        assert_eq!(nested_site.len(), 1);
        let path = |frames: &[usize], calls: Vec<Site>| ActivePath {
            frames: frames.iter().copied().map(FrameKey::Function).collect(),
            calls,
            duties: Vec::new(),
        };
        let expected = vec![
            path(&[root], vec![]),
            path(&[root, leaf], vec![direct[0].clone()]),
            path(&[root, leaf], vec![direct[1].clone()]),
            path(&[root, outer], vec![outer_site[0].clone()]),
            path(
                &[root, outer, leaf],
                vec![outer_site[0].clone(), nested_site[0].clone()],
            ),
            path(&[root, leaf], vec![direct[2].clone()]),
        ];
        let baseline = expected_shape(recipe, expected);
        assert_path_guard_controls(recipe, &baseline);
        let shape_result = derive_shape(recipe);
        assert_eq!(shape_result, Ok(baseline));
        let shape = shape_result.unwrap();
        assert_inventory(recipe, &shape);
    }

    fn traversal_fixture(callback: bool) -> BodyOperations {
        let body: syn::Expr = if callback {
            syn::parse_quote!(items.iter().all(|item| leaf(item)))
        } else {
            syn::parse_quote!({
                for item in items.iter() {
                    leaf(item);
                }
                true
            })
        };
        classified(&syn::parse_quote! {
            fn is_valid(instance: &serde_json::Value) -> bool {
                match instance { serde_json::Value::Array(items) => #body, _ => false }
            }
            fn leaf(instance: &serde_json::Value) -> bool { instance.is_null() }
        })
    }

    fn traversal_site(recipe: &Recipe) -> (Site, String) {
        let mut result = Vec::new();
        for row in recipe.functions.values() {
            model::walk(&row.body, &mut |op| {
                if let Kind::Iterate { callee, .. } = &op.kind {
                    result.push((op.site.clone(), callee.clone()));
                }
                Ok(())
            })
            .unwrap();
        }
        assert_eq!(result.len(), 1);
        result.remove(0)
    }

    fn assert_traversal_overlap(operations: &BodyOperations, callback: bool) {
        let recipe = operations.recipe();
        let root = function(recipe, "is_valid");
        let leaf = function(recipe, "leaf");
        let (site, callee) = traversal_site(recipe);
        let protocol = StackDuty {
            site: site.clone(),
            kind: DutyKind::Primitive(Primitive::IteratorProtocol, callee),
        };
        assert!(expected_duties(recipe).contains(&protocol));
        let call = sites(recipe, root, leaf);
        assert_eq!(call.len(), 1);
        let mut frames = vec![FrameKey::Function(root)];
        let mut calls = Vec::new();
        if callback {
            frames.push(FrameKey::Callback(site.clone()));
            calls.push(site);
        }
        frames.push(FrameKey::Function(leaf));
        calls.push(call[0].clone());
        let expected = ActivePath {
            frames,
            calls,
            duties: if callback {
                vec![protocol.clone()]
            } else {
                vec![]
            },
        };
        let shape_result = derive_shape(recipe);
        assert_eq!(
            shape_result
                .as_ref()
                .map(|shape| shape.paths.contains(&expected)),
            Ok(true)
        );
        let shape = shape_result.unwrap();
        assert_inventory(recipe, &shape);
        if !callback {
            assert!(
                !shape
                    .paths
                    .iter()
                    .any(|path| path.frames.contains(&FrameKey::Function(leaf))
                        && path.duties.contains(&protocol))
            );
        }
        let retained = GeneratedStackData {
            shape,
            partial_cleanup: Vec::new(),
            unwind_cleanup: Vec::new(),
        };
        assert_eq!(
            retained.function_frames().count(),
            2,
            "the traversal fixture declares only is_valid and leaf, excluding its callback frame"
        );
    }

    fn assert_option_and_service_duties() {
        let operations = classified(&syn::parse_quote! {
            fn is_valid(instance: &serde_json::Value) -> bool {
                let value = Some(instance);
                value.map(|item| leaf(item)).is_some()
            }
            fn leaf(instance: &serde_json::Value) -> bool { instance.is_null() }
        });
        let recipe = operations.recipe();
        let duties = expected_duties(recipe);
        assert!(duties.iter().any(|duty| duty.kind == DutyKind::Cleanup));
        let protocol = duties.iter().find(|duty| {
            matches!(&duty.kind, DutyKind::Primitive(Primitive::ValueAccess, callee) if callee == "Option::map")
        }).unwrap();
        let oracle = expected_shape(recipe, required_paths(recipe));
        assert_duty_guard_controls(recipe, &oracle, &DutyKind::Cleanup);
        let shape_result = derive_shape(recipe);
        assert_eq!(
            shape_result.as_ref().map(|shape| &shape.duties),
            Ok(&duties)
        );
        let shape = shape_result.unwrap();
        assert_inventory(recipe, &shape);
        assert!(shape.paths.iter().any(|path| {
            path.frames
                .contains(&FrameKey::Callback(protocol.site.clone()))
                && path.duties.contains(protocol)
        }));
        // Missing owner-supported fixture DATA must refuse. The positively
        // bound service and exact retained path are checked separately below.
        let clock: syn::File = syn::parse_quote! {
            fn is_valid(expired: &mut dyn FnMut() -> bool) -> bool { !expired() }
        };
        assert_eq!(
            operations::classify_source_body(&clock, &[], &[]),
            Err(operations::Refusal::MissingServiceBinding(
                ExternalService::Clock
            ))
        );
    }

    #[test]
    fn callbacks_and_opaque_stack_duties_are_not_inline_loops() {
        let inline = traversal_fixture(false);
        let callback = traversal_fixture(true);
        assert_eq!(traversal_site(inline.recipe()).1, "Iterator::next/for");
        assert_eq!(traversal_site(callback.recipe()).1, "Iterator::all");
        assert_traversal_overlap(&inline, false);
        assert_traversal_overlap(&callback, true);
        assert_option_and_service_duties();
        assert_clock_duty();
    }

    fn assert_clock_duty() {
        let syntax: syn::File = syn::parse_quote! {
            fn is_valid(expired: &mut dyn FnMut() -> bool) -> bool { !expired() }
        };
        let binding = operations::clock_binding_fixture();
        let classification =
            operations::classify_source_body(&syntax, &[], slice::from_ref(&binding));
        assert_eq!(
            classification
                .as_ref()
                .map(|body| body.recipe().roots.len()),
            Ok(1)
        );
        let operations = classification.unwrap();
        let recipe = operations.recipe();
        let root = function(recipe, "is_valid");
        let duties = expected_duties(recipe);
        assert_eq!(duties.len(), 1);
        let duty = duties.first().unwrap();
        assert_eq!(duty.site.function, root);
        assert!(!duty.site.lexical.is_empty());
        assert_eq!(duty.kind, DutyKind::Service(binding.clone()));
        let expected = expected_shape(
            recipe,
            vec![
                ActivePath {
                    frames: vec![FrameKey::Function(root)],
                    calls: vec![],
                    duties: vec![],
                },
                ActivePath {
                    frames: vec![FrameKey::Function(root)],
                    calls: vec![],
                    duties: vec![duty.clone()],
                },
            ],
        );
        assert_eq!(expected.duties, duties);
        assert_duty_guard_controls(recipe, &expected, &DutyKind::Service(binding));
        let shape_result = derive_shape(recipe);
        assert_eq!(shape_result, Ok(expected));
        let shape = shape_result.unwrap();
        assert_inventory(recipe, &shape);
    }

    fn retarget(op: &mut Op, from: usize, to: usize) -> bool {
        if let Kind::Call { target, .. } = &mut op.kind {
            assert_eq!(*target, from);
            *target = to;
            true
        } else if let Kind::Scope { steps, .. } = &mut op.kind {
            steps.iter_mut().any(|step| retarget(step, from, to))
        } else {
            false
        }
    }

    fn assert_hypothetical_target_is_separate() {
        // Existing target evaluator, explicitly hypothetical. No conversion
        // from captured StackShape into its fixture witnesses is provided.
        let owner = SourceHelper {
            source_owner: "private_stack_fixture",
            source_sha256: "fake_source",
            helper: "leaf",
        };
        let formula = LogicalFormula {
            path: CallPath::Frame(owner),
            required_frames: vec![owner],
        };
        let identity = TargetIdentity {
            artifact_sha256: "fake_artifact",
            compiler: "fake_compiler",
            target: "fake_target",
            profile: "fake_profile",
            features: "fake_features",
            abi: "fake_abi",
            panic_mode: "fake_unwind",
        };
        assert_eq!(
            evaluate_hypothetical(
                &formula,
                DepthInputs {
                    schema_levels: 1,
                    instance_containers: 1
                },
                identity,
                &[]
            ),
            Err(StackRefusal::MissingTargetFact(owner))
        );
    }

    #[test]
    fn source_cycles_and_missing_callees_are_not_target_frame_gaps() {
        let operations = classified(&syn::parse_quote! {
            fn is_valid(instance: &serde_json::Value) -> bool { leaf(instance) }
            fn leaf(instance: &serde_json::Value) -> bool { true }
        });
        let recipe = operations.recipe();
        let root = function(recipe, "is_valid");
        let leaf = function(recipe, "leaf");
        assert_eq!(recipe.roots, vec![root]);
        assert_eq!(sites(recipe, root, leaf).len(), 1);
        assert_eq!(
            derive_shape(recipe).as_ref().map(|shape| &shape.roots),
            Ok(&recipe.roots)
        );
        let mut missing = recipe.clone();
        assert_eq!(missing.functions.remove(&leaf).unwrap().identity, "leaf");
        assert_eq!(derive_shape(&missing), Err(Refusal::MissingCallee(leaf)));
        let mut cycle = recipe.clone();
        assert!(retarget(
            &mut cycle.functions.get_mut(&root).unwrap().body,
            leaf,
            root
        ));
        assert_eq!(sites(&cycle, root, root).len(), 1);
        assert_eq!(derive_shape(&cycle), Err(Refusal::Cycle(root)));
        assert_hypothetical_target_is_separate();
    }
}
