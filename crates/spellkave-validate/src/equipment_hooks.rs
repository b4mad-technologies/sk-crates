use crate::{Diagnostic, LiveVocabulary, Severity};
use serde_json::{json, Value};
use spellkave_schema::{EffectDefinitionRow, Manifest};
use std::collections::{BTreeMap, BTreeSet};

pub const MF_VAL_EQUIPMENT_HOOK_SELF_TARGET: &str = "MF-VAL-416";

pub(super) fn validate(
    manifest: &Manifest,
    applying: &Manifest,
    live: Option<&LiveVocabulary>,
    diags: &mut Vec<Diagnostic>,
) {
    let mut writes_by_template = BTreeMap::<_, Vec<_>>::new();
    let live_writes = live
        .into_iter()
        .flat_map(|live| &live.equipment_hook_frame_writes);
    for row in applying.consequence_frame_writes.iter().chain(live_writes) {
        writes_by_template
            .entry(row.template_id.as_str())
            .or_default()
            .push(row);
    }
    let template_effects: BTreeMap<_, _> = manifest
        .consequence_templates
        .iter()
        .map(|row| (row.template_id.as_str(), row.effect_refs_csv.as_str()))
        .collect();
    let effects: BTreeMap<_, _> = live
        .into_iter()
        .flat_map(|live| &live.equipment_hook_effects)
        .map(|row| (row.effect_def_id.as_str(), (row, false)))
        .chain(
            applying
                .effect_definitions
                .iter()
                .map(|row| (row.effect_def_id.as_str(), (row, true))),
        )
        .collect();
    let applying_definitions: BTreeSet<_> = applying
        .entity_definitions
        .iter()
        .map(|row| row.entity_def_id.as_str())
        .collect();
    let applying_templates: BTreeSet<_> = applying
        .consequence_templates
        .iter()
        .map(|row| row.template_id.as_str())
        .collect();

    for definition in &manifest.entity_definitions {
        let entity_def_id = definition.entity_def_id.as_str();
        for (field, template) in [
            (
                "on_equip_consequence_id",
                definition.on_equip_consequence_id.as_str(),
            ),
            (
                "on_unequip_consequence_id",
                definition.on_unequip_consequence_id.as_str(),
            ),
        ] {
            if template.is_empty() {
                continue;
            }
            for row in writes_by_template.get(template).into_iter().flatten() {
                if let Some(operation) = self_target_write(&row.frame_write, entity_def_id) {
                    let ordinal = row.ordinal;
                    diags.push(diagnostic(
                        entity_def_id,
                        field,
                        template,
                        &format!("frame write {ordinal} ({operation})"),
                        json!({"ordinal": ordinal, "operation": operation}),
                    ));
                }
            }

            // An effect-only delta can change a hook without publishing either
            // the entity definition or the consequence template again.
            let hook_changed = applying_definitions.contains(entity_def_id)
                || applying_templates.contains(template);
            let effect_refs = template_effects.get(template).copied().unwrap_or_default();
            for effect_id in effect_refs
                .split(',')
                .map(str::trim)
                .filter(|id| !id.is_empty())
            {
                let Some(&(effect, effect_changed)) = effects.get(effect_id) else {
                    continue;
                };
                if (hook_changed || effect_changed) && despawns_target_item(effect) {
                    diags.push(diagnostic(
                        entity_def_id,
                        field,
                        template,
                        &format!("effect '{effect_id}' (Despawn)"),
                        json!({"effect_def_id": effect_id, "operation": "Despawn"}),
                    ));
                }
            }
        }
    }
}

fn diagnostic(
    entity_def_id: &str,
    field: &str,
    template: &str,
    operation: &str,
    mut details: Value,
) -> Diagnostic {
    details["entity_def_id"] = json!(entity_def_id);
    details["template_id"] = json!(template);
    Diagnostic {
        code: MF_VAL_EQUIPMENT_HOOK_SELF_TARGET.into(),
        severity: Severity::Fatal,
        message: format!(
            "entity definition '{entity_def_id}' uses template '{template}' as its {field}, but {operation} can move or remove the hooked item"
        ),
        path: format!("entity_definitions.{field}"),
        span: None,
        hint: Some("Move or remove the item outside the equipment hook.".into()),
        details: Some(details),
    }
}

fn self_target_write(write: &Value, entity_def_id: &str) -> Option<&'static str> {
    if write.get("PickupTargetItem").is_some() {
        return Some("PickupTargetItem");
    }
    for (operation, selector) in [("DeleteEntity", "entity"), ("RelocateEntity", "target_ref")] {
        if write
            .get(operation)
            .and_then(|fields| fields.get(selector))
            .and_then(Value::as_str)
            == Some("TargetItem")
        {
            return Some(operation);
        }
    }
    for operation in ["EquipItem", "UnequipItem", "RemoveItem"] {
        let Some(source) = write.get(operation).and_then(|fields| fields.get("source")) else {
            continue;
        };
        if source.get("TargetItem").is_some_and(Value::is_object)
            || (operation != "UnequipItem" && inventory_selects_definition(source, entity_def_id))
        {
            return Some(operation);
        }
    }
    write
        .pointer("/ForEachActorInRadius/body")
        .and_then(Value::as_array)
        .and_then(|body| {
            body.iter()
                .find_map(|write| self_target_write(write, entity_def_id))
        })
}

fn inventory_selects_definition(source: &Value, entity_def_id: &str) -> bool {
    let Some(inventory) = source.get("ActorInventoryItem") else {
        return false;
    };
    if inventory.get("actor_ref").and_then(Value::as_str) != Some("Actor") {
        return false;
    }
    match inventory
        .get("selection")
        .filter(|selection| !selection.is_null())
    {
        Some(selection) => selection
            .get("allowed_ids")
            .and_then(Value::as_array)
            .is_some_and(|ids| ids.iter().any(|id| id.as_str() == Some(entity_def_id))),
        None => inventory.get("item_def_id").and_then(Value::as_str) == Some(entity_def_id),
    }
}

fn despawns_target_item(effect: &EffectDefinitionRow) -> bool {
    // The effect dispatcher admits exactly one nonempty primitive.
    let mut primitives = effect
        .primitives_csv
        .split(',')
        .map(str::trim)
        .filter(|p| !p.is_empty());
    if primitives.next() != Some("Despawn") || primitives.next().is_some() {
        return false;
    }
    let Ok(parameters) = serde_json::from_str::<Value>(&effect.parameters_schema_json) else {
        return false;
    };
    matches!(
        parameters
            .pointer("/target_ref/kind")
            .and_then(Value::as_str),
        Some("entity" | "binding")
    ) && parameters.pointer("/target_ref/id").and_then(Value::as_str) == Some("TargetItem")
}
