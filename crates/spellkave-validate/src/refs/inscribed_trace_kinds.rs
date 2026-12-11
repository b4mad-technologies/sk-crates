//! `Inscribe.kind` names a defined trace kind.

use super::*;

/// The server's own word for an environment-state write. It has no
/// `trace_kind_definitions` row.
const ENVIRONMENT_STATE_KIND: &str = "spatial_environment_state";

/// Check the frame writes of the applying manifest only. Stored writes that
/// the validator reads for context must not block an unrelated apply.
///
/// A kind resolves against the definitions of the manifest and of the live
/// world, whatever bundle owns it: play looks the kind up by id alone.
pub(super) fn validate(
    manifest: &Manifest,
    applying_manifest: &Manifest,
    index: &RefIndex,
    live: Option<&LiveVocabulary>,
    diags: &mut Vec<Diagnostic>,
) {
    let known: BTreeSet<&str> = manifest
        .trace_kind_definitions
        .iter()
        .map(|row| row.kind_id.as_str())
        .chain(
            live.into_iter()
                .flat_map(|live| live.trace_kinds.keys().map(String::as_str)),
        )
        .collect();
    let template_bundle: BTreeMap<&str, &str> = manifest
        .consequence_templates
        .iter()
        .map(|row| (row.template_id.as_str(), row.bundle_id.as_str()))
        .collect();
    let present: BTreeSet<&str> = manifest
        .bundles
        .iter()
        .map(|row| row.bundle_id.as_str())
        .collect();

    for row in &applying_manifest.consequence_frame_writes {
        let owning_bundle = template_bundle
            .get(row.template_id.as_str())
            .copied()
            .unwrap_or("");
        let path = format!(
            "consequence_frame_writes.frame_write (template '{}', ordinal {})",
            row.template_id, row.ordinal
        );
        let mut kinds = Vec::new();
        inscribed_kinds(&row.frame_write, &mut kinds);
        for kind in kinds {
            if kind == ENVIRONMENT_STATE_KIND || known.contains(kind) {
                continue;
            }
            check_frame_write_ref(
                owning_bundle,
                kind,
                &BTreeMap::new(),
                &index.bundle_scope,
                &present,
                live.is_some(),
                MF_VAL_FRAME_WRITE_TRACE_KIND_REF,
                "Inscribe.kind",
                "trace_kind_definitions",
                &path,
                diags,
            );
        }
    }
}

/// Collect `Inscribe.kind`, also from the nested operations of a frame write.
fn inscribed_kinds<'a>(value: &'a serde_json::Value, kinds: &mut Vec<&'a str>) {
    match value {
        serde_json::Value::Array(items) => {
            for item in items {
                inscribed_kinds(item, kinds);
            }
        }
        serde_json::Value::Object(map) => {
            for (key, inner) in map {
                if key == "Inscribe" {
                    if let Some(kind) = inner.get("kind").and_then(serde_json::Value::as_str) {
                        kinds.push(kind);
                        continue;
                    }
                }
                inscribed_kinds(inner, kinds);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{validate_manifest_with_world, Severity};
    use spellkave_schema::{ConsequenceFrameWriteRow, TraceKindDefinitionRow};

    fn inscribe(kind: &str) -> serde_json::Value {
        serde_json::json!({"Inscribe": {
            "kind": kind,
            "location_kind": "binding",
            "location_ref": "ActorSpatialRef",
            "payload_json": "{}",
        }})
    }

    fn manifest(frame_write: serde_json::Value, depends_on: &[&str]) -> Manifest {
        let bundle = serde_json::json!({
            "bundle_id": "garden",
            "display_name": "Garden",
            "author": "test",
            "version": "1.0.0",
            "depends_on": depends_on,
        });
        let template = serde_json::json!({
            "template_id": "garden/leave_mark",
            "bundle_id": "garden",
        });
        Manifest {
            bundles: vec![serde_json::from_value(bundle).expect("bundle row")],
            consequence_templates: vec![serde_json::from_value(template).expect("template row")],
            consequence_frame_writes: vec![ConsequenceFrameWriteRow {
                template_id: "garden/leave_mark".into(),
                ordinal: 0,
                frame_write,
            }],
            ..Manifest::default()
        }
    }

    fn findings(manifest: &Manifest, live: Option<&LiveVocabulary>) -> Vec<Severity> {
        validate_manifest_with_world(manifest, &BTreeSet::new(), live)
            .into_iter()
            .filter(|d| d.code == MF_VAL_FRAME_WRITE_TRACE_KIND_REF)
            .map(|d| d.severity)
            .collect()
    }

    fn definition(kind_id: &str) -> TraceKindDefinitionRow {
        TraceKindDefinitionRow {
            kernel_role: String::new(),
            kind_id: kind_id.into(),
            bundle_id: "garden".into(),
            location_kinds: "place_node".into(),
            schema_json: String::new(),
            perceptible_for_ticks: None,
            description: "A chalk mark.".into(),
        }
    }

    #[test]
    fn an_undefined_kind_is_fatal() {
        let manifest = manifest(inscribe("garden/mark"), &[]);
        assert_eq!(findings(&manifest, None), [Severity::Fatal]);
    }

    #[test]
    fn a_kind_of_the_manifest_resolves() {
        let mut manifest = manifest(inscribe("garden/mark"), &[]);
        manifest
            .trace_kind_definitions
            .push(definition("garden/mark"));
        assert_eq!(findings(&manifest, None), []);
    }

    #[test]
    fn a_kind_of_the_live_world_resolves() {
        let manifest = manifest(inscribe("garden/mark"), &[]);
        let live = LiveVocabulary {
            trace_kinds: BTreeMap::from([("garden/mark".into(), "elsewhere".into())]),
            ..LiveVocabulary::default()
        };
        assert_eq!(findings(&manifest, Some(&live)), []);
    }

    #[test]
    fn an_absent_dependency_is_trusted_offline_and_fatal_at_admission() {
        let manifest = manifest(inscribe("core/mark"), &["core"]);
        assert_eq!(findings(&manifest, None), [Severity::Info]);
        assert_eq!(
            findings(&manifest, Some(&LiveVocabulary::default())),
            [Severity::Fatal]
        );
    }

    #[test]
    fn a_nested_inscribe_is_checked() {
        let nested = serde_json::json!({"ForEachActorInRadius": {
            "center_ref": "ActorSpatialRef",
            "shape_id": "core/area/sphere",
            "body": [inscribe("garden/mark")],
        }});
        assert_eq!(findings(&manifest(nested, &[]), None), [Severity::Fatal]);
    }

    #[test]
    fn the_environment_state_word_needs_no_definition() {
        let manifest = manifest(inscribe(ENVIRONMENT_STATE_KIND), &[]);
        assert_eq!(findings(&manifest, None), []);
    }
}
