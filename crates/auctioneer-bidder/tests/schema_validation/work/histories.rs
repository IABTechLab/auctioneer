//! Per-fresh-cache histories. These bounds do not price engine work or certify
//! any target, and cannot replace the enclosing source/capture closing checks.

use super::{ContextSources, partition::CoupledPopulation};
use crate::schema_build::application::CapturedSeed;
use crate::schema_residency::descriptor::ValidationView;
use crate::schema_validation::handoff::SourceInputs;
use auctioneer_bidder::schema::SchemaInputLimits;
use serde_json::Value;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct SearchHistory {
    pub identity: String,
    pub pattern: String,
    pub input_bytes: u64,
    pub calls: u64,
}

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum Refusal {
    Source,
    Dispatch,
    Hostname,
    Programs,
}

#[derive(Debug)]
struct FreshSchedule {
    limits: SchemaInputLimits,
    population: CoupledPopulation,
}

fn fresh_schedule(_sources: &ContextSources<'_>) -> Result<FreshSchedule, Refusal> {
    Err(Refusal::Dispatch)
}

fn hostname_history(_source: &[u8], _pattern: &str) -> Result<(u64, u64), Refusal> {
    Err(Refusal::Hostname)
}

fn bind_programs<'a>(
    _graph: &Value,
    _owner: &str,
    _marker: &str,
    _searches: impl Iterator<Item = (&'a str, u64)>,
    _input_bytes: u64,
) -> Result<Vec<SearchHistory>, Refusal> {
    Err(Refusal::Programs)
}

pub(in crate::schema_validation) fn source_search_histories(
    _inputs: &SourceInputs<'_>,
    _seed: &CapturedSeed,
    _view: ValidationView<'_>,
) -> Result<Vec<SearchHistory>, Refusal> {
    Err(Refusal::Source)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sources() -> ContextSources<'static> {
        ContextSources {
            native: super::super::NATIVE,
            budget: super::super::BUDGET,
            input: super::super::INPUT,
            json_size: super::super::JSON_SIZE,
            exchange_schema: super::super::EXCHANGE_SCHEMA,
            exchange_run: super::super::EXCHANGE_RUN,
            exchange_split: super::super::EXCHANGE_SPLIT,
            exchange_limits: super::super::EXCHANGE_LIMITS,
            dispatch_generator: super::super::DISPATCH_GENERATOR,
            formats: super::super::FORMATS,
        }
    }

    fn changed(source: &[u8], from: &str, to: &str) -> Vec<u8> {
        let original = std::str::from_utf8(source).unwrap();
        assert_eq!(original.matches(from).count(), 1, "unique source control");
        original.replacen(from, to, 1).into_bytes()
    }

    #[test]
    fn fresh_dispatch_uses_source_limits_and_one_validation_per_cache() {
        let schedule = fresh_schedule(&sources()).unwrap();
        assert_eq!(
            (
                schedule.limits.serialized_bytes,
                schedule.limits.nodes,
                schedule.limits.depth
            ),
            (65_536, 4_096, 32)
        );
        assert_eq!(
            schedule.population,
            CoupledPopulation {
                factories: 1,
                validations: 1
            }
        );
        for (from, to) in [
            (
                "let mut cache = #marker::new_search_cache()?;",
                "let mut cache = #marker::new_search_cache()?; let _other = #marker::new_search_cache()?;",
            ),
            (
                "Some(#marker::is_valid(value, &mut cache))",
                "Some(#marker::is_valid(value, &mut cache) && #marker::is_valid(value, &mut cache))",
            ),
            (
                "#marker::is_valid(value, &mut cache)",
                "#marker::is_valid(value, &mut other)",
            ),
            (
                "#(#validators,)*\n                _ => None,",
                "#(#validators,)*\n                _ => Some(true),",
            ),
        ] {
            let dispatch = changed(sources().dispatch_generator, from, to);
            let supplied = ContextSources {
                dispatch_generator: &dispatch,
                ..sources()
            };
            assert_eq!(fresh_schedule(&supplied).err(), Some(Refusal::Dispatch));
        }
        for (from, to) in [
            (
                "serialized_bytes: 0x0001_0000",
                "serialized_bytes: 0x0001_0001",
            ),
            ("nodes: 4_096", "nodes: 4_097"),
            ("depth: 32", "depth: 33"),
        ] {
            let native = changed(sources().native, from, to);
            let supplied = ContextSources {
                native: &native,
                ..sources()
            };
            assert_eq!(fresh_schedule(&supplied).err(), Some(Refusal::Source));
        }
    }

    #[test]
    fn hostname_history_is_guarded_and_fresh_not_callback_population() {
        let source = sources().formats;
        let pattern = r"^([a-zA-Z0-9]|[a-zA-Z0-9][a-zA-Z0-9\-]{0,61}[a-zA-Z0-9])(\.([a-zA-Z0-9]|[a-zA-Z0-9][a-zA-Z0-9\-]{0,61}[a-zA-Z0-9]))*$";
        assert_eq!(hostname_history(source, pattern), Ok((255, 1)));
        for (from, to) in [
            ("value.len() < 256", "value.len() <= 256"),
            (
                "let mut cache = pattern.create_cache();",
                "let mut cache = pattern.create_cache(); let _other = pattern.create_cache();",
            ),
            (".earliest(true)", ".earliest(false)"),
            (".pool_capacity(1)", ".pool_capacity(2)"),
        ] {
            let mutation = changed(source, from, to);
            assert_eq!(hostname_history(&mutation, pattern), Err(Refusal::Hostname));
        }
        assert_eq!(
            hostname_history(source, "^fake_changed$"),
            Err(Refusal::Hostname)
        );
    }

    fn graph() -> Value {
        json!({"declarations": [{
            "owner": "fake_schema", "marker": "StagedSchema7", "programs": [
                {"symbol":"PATTERN_B", "identity":"fake:b", "pattern":"z$"},
                {"symbol":"PATTERN_A", "identity":"fake:a", "pattern":"^x"}
            ]
        }]})
    }

    fn bind(graph: &Value, bounds: &[(&str, u64)]) -> Result<Vec<SearchHistory>, Refusal> {
        bind_programs(
            graph,
            "fake_schema",
            "StagedSchema7",
            bounds.iter().copied(),
            29,
        )
    }

    #[test]
    fn program_histories_join_symbols_not_order_or_equal_patterns() {
        let bounds = [("__fake_impl::PATTERN_A", 7), ("__fake_impl::PATTERN_B", 0)];
        assert_eq!(
            bind(&graph(), &bounds),
            Ok(vec![
                SearchHistory {
                    identity: "fake:a".into(),
                    pattern: "^x".into(),
                    input_bytes: 29,
                    calls: 7
                },
                SearchHistory {
                    identity: "fake:b".into(),
                    pattern: "z$".into(),
                    input_bytes: 29,
                    calls: 0
                },
            ])
        );
        let mut equal = graph();
        equal["declarations"][0]["programs"][0]["pattern"] = json!("^x");
        let rows = bind(&equal, &bounds).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(
            (&rows[0].identity, rows[0].calls),
            (&"fake:a".to_owned(), 7)
        );
        assert_eq!(
            (&rows[1].identity, rows[1].calls),
            (&"fake:b".to_owned(), 0)
        );
        let mut reverse = bounds;
        reverse.reverse();
        let mut rows = bind(&graph(), &reverse).unwrap();
        rows.sort_by(|left, right| left.identity.cmp(&right.identity));
        assert_eq!((rows[0].calls, rows[1].calls), (7, 0));
    }

    #[test]
    fn program_history_coverage_refuses_independent_owner_and_symbol_drift() {
        let bounds = [("__fake_impl::PATTERN_A", 7), ("__fake_impl::PATTERN_B", 0)];
        assert_eq!(bind(&graph(), &bounds).as_ref().map(|_| ()), Ok(()));
        for path in ["owner", "marker"] {
            let mut mutation = graph();
            mutation["declarations"][0][path] = json!("fake_other");
            assert_eq!(bind(&mutation, &bounds), Err(Refusal::Programs));
        }
        for bounds in [
            vec![("__fake_impl::PATTERN_A", 7)],
            vec![("__fake_impl::PATTERN_A", 7), ("__fake_impl::PATTERN_A", 0)],
            vec![("__fake_impl::PATTERN_A", 7), ("__fake_impl::OTHER", 0)],
        ] {
            assert_eq!(bind(&graph(), &bounds), Err(Refusal::Programs));
        }
        let mut duplicate = graph();
        let declaration = duplicate["declarations"][0].clone();
        duplicate["declarations"]
            .as_array_mut()
            .unwrap()
            .push(declaration);
        assert_eq!(bind(&duplicate, &bounds), Err(Refusal::Programs));
        for field in ["symbol", "identity"] {
            let mut duplicate = graph();
            duplicate["declarations"][0]["programs"][1][field] =
                duplicate["declarations"][0]["programs"][0][field].clone();
            assert_eq!(bind(&duplicate, &bounds), Err(Refusal::Programs));
        }
    }
}
