// Generated from the Spellkave world module. Do not edit.

//! Stable refusal codes for world and control operations.
//!
//! <!-- client-guide: reducer-errors -->
//! # Read a refused call
//!
//! [Concepts](concepts.md#attempt-and-outcome) explains why the server has two
//! ways to refuse. This page says how a client reads both.
//!
//! The server tells a client in two ways that it did not do what a call asked.
//! A client has to handle both.
//!
//! | Channel | What the client sees | What the server kept |
//! | --- | --- | --- |
//! | Returned error | The call rejects with an error text that holds a JSON refusal. | Nothing. The server undoes every write of the call. |
//! | Recorded failure | The call resolves. A row says that the attempt failed, and why. | The row, and what the entry of the reducer names. |
//!
//! ## Returned error: the JSON refusal
//!
//! When a client reducer returns an error, the error text is a JSON object with
//! four members.
//!
//! | Member | Meaning |
//! | --- | --- |
//! | `code` | The identifier to branch on. |
//! | `message` | A text for a person who reads a log. |
//! | `retryable` | Whether the server marks the refusal as worth a retry. Most refusals carry `false`. |
//! | `details` | Structured context for the code, or `null`. |
//!
//! ```json
//! {
//!   "code": "SEAT-CAP-001",
//!   "message": "SEAT-CAP-001: identity already holds 3 seats",
//!   "retryable": false,
//!   "details": null
//! }
//! ```
//!
//! The `message` in this example is made up. Branch on `code` and do not parse
//! `message`.
//!
//! With the TypeScript bindings, a refused call rejects its promise. The JSON
//! is the `message` of the error.
//!
//! ```typescript
//! interface Refusal {
//!   code: string;
//!   message: string;
//!   retryable: boolean;
//!   details: unknown;
//! }
//!
//! function parseRefusal(error: unknown): Refusal | undefined {
//!   if (!(error instanceof Error)) return undefined;
//!   try {
//!     const value: unknown = JSON.parse(error.message);
//!     if (
//!       typeof value !== "object" || value === null ||
//!       !("code" in value) || typeof value.code !== "string" ||
//!       !("message" in value) || typeof value.message !== "string" ||
//!       !("retryable" in value) || typeof value.retryable !== "boolean" ||
//!       !("details" in value)
//!     ) return undefined;
//!     return {
//!       code: value.code,
//!       message: value.message,
//!       retryable: value.retryable,
//!       details: value.details,
//!     };
//!   } catch {
//!     return undefined;
//!   }
//! }
//!
//! try {
//!   await connection.reducers.rClaimActor({ actorId, role: "primary" });
//! } catch (error) {
//!   const refusal = parseRefusal(error);
//!   if (refusal?.code === "SEAT-CAP-001") {
//!     // The caller holds as many seats as the world allows.
//!   }
//! }
//! ```
//!
//! Keep the `undefined` case. A call can fail before the reducer runs, for
//! example when the host cannot decode the arguments, and that error holds no
//! JSON refusal.
//!
//! ## Codes
//!
//! The entry of each reducer in [the reducer reference](reference/reducers.md)
//! lists its codes under **Errors**. The package holds the stable codes of the
//! world in `refusal-codes.json`. A stable code is removed or renamed only with
//! a new epoch, see [Versions](versions.md).
//!
//! | Code | Returned by |
//! | --- | --- |
//! {{GENERIC_REDUCER_ERROR}}
//! {{AUTH_DIRECT_CODE}}
//! {{AUTHORING_ERROR}}
//! {{PACE_DUPLICATE}}
//! {{RESOURCE_ID}}
//! {{RESOURCE_BOUNDS}}
//! {{RESOURCE_INITIAL}}
//! {{RESOURCE_BUNDLE}}
//! {{RESOURCE_DEFINITION}}
//! {{RESOURCE_ENTITY}}
//! {{RESOURCE_OVERRIDE}}
//! {{RESOURCE_CONFLICT}}
//! {{SEAT_CAP_REFUSAL_CODE, SEAT_PIN_ERROR, SEAT_ERROR}}
//! {{IDENTITY_ERROR}}
//! {{DRIVER_ADMISSION_ERROR}}
//! {{MOVE_LANDING_ERROR}}
//! {{SENSE_QUERY_ERROR}}
//! {{SPATIAL_NODE_ERROR}}
//! {{SESSION_ERROR}}
//! {{REACTION_ERROR}}
//! {{ARBITRATION_ERROR}}
//! {{DEFERRAL_ERROR}}
//! {{AUTONOMY_ERROR}}
//! {{CLAIM_TARGET_ERROR}}
//! {{SPAWN_ERROR}}
//! {{TRACE_BODY_ERROR}}
//! {{TRACE_LANDING_ERROR}}
//! {{TRACE_KIND_ERROR}}
//! {{SPATIAL_POSITION_ERROR}}
//! {{SESSION_PARTICIPANTS_CODE}}
//! {{SESSION_GRID_LIMIT_CODE}}
//! | `MF-APPLY-…` and `MF-EXPORT-…` | Manifest apply and export. See [Manifest diagnostics](manifest-diagnostics.md) for the published catalog. |
//! | Other `MF-` codes | See [Manifests](manifests.md). |
//! | Lower-case codes such as `claim_not_offered` or `driver_control_held` | The reducers whose entries list them, among them seat claims and the reducers for driving a body. |
//!
//! ## Recorded failure
//!
//! Three reducers evaluate an attempt in the world and record a refused one:
//! [`r_move`](reference/reducers/r_move.md),
//! [`r_sense`](reference/reducers/r_sense.md) and
//! [`r_manipulate`](reference/reducers/r_manipulate.md). Their call resolves,
//! and a row in
//! [`evaluation_provenance`](reference/views/evaluation_provenance.md)
//! has the `status` `Failed`. `failure_kind` is the value to branch on, and
//! `failure_detail` is a text for a log.
//!
//! ```typescript
//! connection.db.evaluationProvenance.onInsert((_ctx, row) => {
//!   if (row.status.tag === "Failed") {
//!     console.log(row.failureKind, row.failureDetail);
//!   }
//! });
//! ```
//!
//! The view delivers only the rows the caller may see. A missing row does not
//! show that the attempt succeeded. Confirm success from the state the call
//! changes, such as the position of the body after `r_move`.
//!
//! When the sender lacks authority to act through the body, `r_move` and
//! `r_sense` return `AUTH-CONTROL-001` without recording an attempt.
//! `r_manipulate` records this refusal as `actor_authorization_failed`.
//! The reducer entries list more specific seat-pin and driver refusals.
//!
//! Manifest reducers use both channels in two steps. The call returns an error
//! when the server refuses the request. An accepted request is applied later,
//! and a failure of that step is a row in
//! [`manifest_apply_outcome`](reference/tables/manifest_apply_outcome.md).
//! [Manifests](manifests.md) describes the steps.
//! <!-- /client-guide -->

/// Seat cap reached on a runtime seat claim (`world-mutation-semantics`).
/// Client guide: Seat claims, releases and seat administration. See [Identity and seats](identity-and-seats.md).
pub const SEAT_CAP_REFUSAL_CODE: &str = "SEAT-CAP-001";

// Driver assignment and summon refusals (`r_assign_driver`), mapped by the
// `sk` NPC setup.
pub const DRIVE_REQUIRES_OWNED_PRESENCE: &str = "drive_requires_owned_presence";
pub const DRIVE_REQUIRES_NON_PRESENCE_BODY: &str = "drive_requires_non_presence_body";
pub const DRIVE_TARGET_IS_OFFERED: &str = "drive_target_is_offered";
pub const DRIVE_TARGET_IS_BINDING_SUBJECT: &str = "drive_target_is_binding_subject";
pub const DRIVE_REQUIRES_EXTENT: &str = "drive_requires_extent";
pub const DRIVE_IDENTITY_MUST_BE_SEPARATE: &str = "drive_identity_must_be_separate";
pub const DRIVER_ROW_NOT_ASSIGNED: &str = "driver_row_not_assigned";
pub const DRIVE_IDENTITY_ALREADY_BOUND: &str = "drive_identity_already_bound";
pub const DRIVER_CONTROL_MISSING_STATE: &str = "driver_control_missing_state";
pub const DRIVER_ASSIGN_WHILE_HELD: &str = "driver_assign_while_held";
pub const DRIVER_ASSIGNMENT_NOT_ISOLATED: &str = "driver_assignment_not_isolated";
pub const DRIVER_SUMMON_MISSING_BODY: &str = "driver_summon_missing_body";
pub const DRIVER_SUMMON_WHILE_HELD: &str = "driver_summon_while_held";
pub const DRIVER_RELEASE_WHILE_HELD: &str = "driver_release_while_held";
pub const TARGET_IS_PRESENCE_BODY: &str = "target_is_presence_body";
/// `r_react`, for a reaction window deeper than the nesting limit.
pub const REACTION_DEPTH_EXCEEDED: &str = "reaction_depth_exceeded";

pub const CONTROL_APP_RECEIPT_RUN_ID: &str = "CONTROL-APP-RECEIPT-RUN-ID-001";
pub const GENERIC_REDUCER_ERROR: &str = "REDUCER-ERROR-001";

// Authorization and the initial classified Layer-2 reducer errors.
pub const AUTH_CONTROL_CODE: &str = "AUTH-CONTROL-001";
/// Client guide: Reducers for authoring, operation and administration, when the caller lacks the authority the entry names.
pub const AUTH_DIRECT_CODE: &str = "AUTH-DIRECT-001";
/// Client guide: Driver management, steering preparation and action admission, when a refusal has no more specific driver code.
pub const DRIVER_ADMISSION_ERROR: &str = "ACTOR-DRIVER-001";
/// Client guide: `r_move`, when a caller that steers a body may not land it on the destination.
pub const MOVE_LANDING_ERROR: &str = "MOVE-LANDING-001";
/// Client guide: `r_sense`, for a malformed query.
pub const SENSE_QUERY_ERROR: &str = "SENSE-QUERY-001";
/// Client guide: Entity creation and position setting, when the destination place node is unknown.
pub const SPATIAL_NODE_ERROR: &str = "SPATIAL-NODE-001";
/// Client guide: Session calls, when the requested session, state, move, outcome, turn count or grid input is invalid.
pub const SESSION_ERROR: &str = "SESSION-ERROR-001";
/// Client guide: Reaction and resolution calls, for an unknown window, an ineligible reactor or an invalid draw selection.
pub const REACTION_ERROR: &str = "REACTION-ERROR-001";
/// Client guide: Arbitration requests and answers, for invalid request data, an unknown request or an ID conflict.
pub const ARBITRATION_ERROR: &str = "ARBITRATION-ERROR-001";
/// Client guide: Deferral resolution, when an explicit outcome names a missing consequence template.
pub const DEFERRAL_ERROR: &str = "DEFERRAL-ERROR-001";
/// Client guide: Independent autonomy classification, for an invalid reason, a missing job or a conflicting classification.
pub const AUTONOMY_ERROR: &str = "AUTONOMY-ERROR-001";
/// Client guide: Claim release, when the target is not a positive entity ID.
pub const CLAIM_TARGET_ERROR: &str = "CLAIM-TARGET-001";
/// Client guide: Spawning an entity from a definition, for an unadmitted landing or a missing definition or node.
pub const SPAWN_ERROR: &str = "SPAWN-ERROR-001";
/// Client guide: `r_inscribe_trace`, when the inscriber is not a body ID.
pub const TRACE_BODY_ERROR: &str = "TRACE-BODY-001";
/// Client guide: `r_inscribe_trace`, when the location is not an admitted place-node landing.
pub const TRACE_LANDING_ERROR: &str = "TRACE-LANDING-001";
/// Client guide: A consequence that inscribes a trace, when the world has no definition of its trace kind.
pub const TRACE_KIND_ERROR: &str = "TRACE-KIND-001";
/// Client guide: `r_actor_wake_up`, when the body has no stored position.
pub const SPATIAL_POSITION_ERROR: &str = "SPATIAL-POSITION-001";
/// Client guide: Session enrolment, when the session definition’s participants predicate does not admit a candidate body.
pub const SESSION_PARTICIPANTS_CODE: &str = "SESSION-PARTICIPANTS-001";
/// Client guide: Opening a tactical grid of more than 1024 cells.
pub const SESSION_GRID_LIMIT_CODE: &str = "SESSION-GRID-LIMIT-001";
/// A direct authoring or validation call returned an unclassified authoring error.
/// Client guide: Authoring and validation reducers, for an error that has no code of its own.
pub const AUTHORING_ERROR: &str = "AUTHORING-ERROR-001";
/// The connection's seat pin does not admit the requested seat.
pub const SEAT_PIN_ERROR: &str = "SEAT-PIN-001";
/// A seat claim, release, or management call returned an unclassified error.
pub const SEAT_ERROR: &str = "SEAT-ERROR-001";
/// An identity binding or trust management call returned an unclassified error.
/// Client guide: Identity administration.
pub const IDENTITY_ERROR: &str = "IDENTITY-ERROR-001";

/// Client guide: `pace_time`, when a previous successful call used the same numeric request key in this world.
pub const PACE_DUPLICATE: &str = "PACE-DUPLICATE-001";
/// Client guide: `resource_definition_create`, when the definition ID is empty.
pub const RESOURCE_ID: &str = "RESOURCE-ID-001";
/// Client guide: Resource definition create or update and entity bound set, when the minimum exceeds the maximum.
pub const RESOURCE_BOUNDS: &str = "RESOURCE-BOUNDS-001";
/// Client guide: Resource definition create or update, when the initial value falls outside the bounds.
pub const RESOURCE_INITIAL: &str = "RESOURCE-INITIAL-001";
/// Client guide: Resource definition create or update and entity bound set, when the supplied nonempty bundle ID is unregistered.
pub const RESOURCE_BUNDLE: &str = "RESOURCE-BUNDLE-001";
/// Client guide: Resource definition update or delete and entity bound set, when the definition is missing.
pub const RESOURCE_DEFINITION: &str = "RESOURCE-DEFINITION-001";
/// Client guide: `entity_resource_bound_set`, when the entity is missing.
pub const RESOURCE_ENTITY: &str = "RESOURCE-ENTITY-001";
/// Client guide: `entity_resource_bound_clear`, when the entity has no override for the resource.
pub const RESOURCE_OVERRIDE: &str = "RESOURCE-OVERRIDE-001";
/// Client guide: `resource_definition_create`, when an existing row with the same ID differs from the proposed row.
pub const RESOURCE_CONFLICT: &str = "RESOURCE-CONFLICT-001";

/// Client guide: The prompt diagnostic found open occurrences with false or unresolved selectors.
pub const PROMPT_CHECK_FINDINGS: &str = "PROMPT-CHECK-FINDINGS-001";
/// Client guide: The prompt diagnostic needs an ordered range containing at most 32 occurrences.
pub const PROMPT_CHECK_LIMIT: &str = "PROMPT-CHECK-LIMIT-001";

/// Stable refusal codes published in the world module contract.
pub const WORLD_STABLE_REFUSAL_CODES: &[&str] = &[
    PROMPT_CHECK_FINDINGS,
    PROMPT_CHECK_LIMIT,
    SEAT_CAP_REFUSAL_CODE,
    DRIVE_REQUIRES_OWNED_PRESENCE,
    DRIVE_REQUIRES_NON_PRESENCE_BODY,
    DRIVE_TARGET_IS_OFFERED,
    DRIVE_TARGET_IS_BINDING_SUBJECT,
    DRIVE_REQUIRES_EXTENT,
    DRIVE_IDENTITY_MUST_BE_SEPARATE,
    DRIVER_ROW_NOT_ASSIGNED,
    DRIVE_IDENTITY_ALREADY_BOUND,
    DRIVER_CONTROL_MISSING_STATE,
    DRIVER_ASSIGN_WHILE_HELD,
    DRIVER_ASSIGNMENT_NOT_ISOLATED,
    DRIVER_SUMMON_MISSING_BODY,
    DRIVER_SUMMON_WHILE_HELD,
    DRIVER_RELEASE_WHILE_HELD,
    TARGET_IS_PRESENCE_BODY,
    REACTION_DEPTH_EXCEEDED,
    GENERIC_REDUCER_ERROR,
    AUTH_CONTROL_CODE,
    AUTH_DIRECT_CODE,
    DRIVER_ADMISSION_ERROR,
    MOVE_LANDING_ERROR,
    SENSE_QUERY_ERROR,
    SPATIAL_NODE_ERROR,
    SESSION_ERROR,
    REACTION_ERROR,
    ARBITRATION_ERROR,
    DEFERRAL_ERROR,
    AUTONOMY_ERROR,
    CLAIM_TARGET_ERROR,
    SPAWN_ERROR,
    TRACE_BODY_ERROR,
    TRACE_LANDING_ERROR,
    TRACE_KIND_ERROR,
    SPATIAL_POSITION_ERROR,
    SESSION_PARTICIPANTS_CODE,
    SESSION_GRID_LIMIT_CODE,
    AUTHORING_ERROR,
    SEAT_PIN_ERROR,
    SEAT_ERROR,
    IDENTITY_ERROR,
    PACE_DUPLICATE,
    RESOURCE_ID,
    RESOURCE_BOUNDS,
    RESOURCE_INITIAL,
    RESOURCE_BUNDLE,
    RESOURCE_DEFINITION,
    RESOURCE_ENTITY,
    RESOURCE_OVERRIDE,
    RESOURCE_CONFLICT,
    // Existing machine tokens emitted by world handlers.
    "anonymous_claim",
    "assigned_identity_requires_isolation",
    "audience_mismatch",
    "claim_not_offered",
    "control_consent_requires_person_primary",
    "driver_control_already_held",
    "driver_control_held",
    "driver_control_missing_token",
    "driver_control_request_conflict",
    "driver_control_requires_service_binding",
    "driver_control_stale_generation",
    "driver_control_wrong_world",
    "invalid_reaction_target",
    "invalid_resolution_mode",
    "receipt_audience_conflict",
    "receipt_conflict",
    "steering_requires_impersonate_extent",
    "steering_requires_person_consent",
    "unknown_issuer",
];

/// Stable refusal codes published in the control module contract.
pub const CONTROL_STABLE_REFUSAL_CODES: &[&str] =
    &[GENERIC_REDUCER_ERROR, CONTROL_APP_RECEIPT_RUN_ID];

/// Names the subject of a refusal, such as `session 5`, after its text,
/// without hiding the code from the code reader.
///
/// The code reader looks for a stable code in the first two parts of the
/// text split at `": "`. A bare code such as `driver_control_missing_token`
/// is one part, so a subject after `"; "` would join that part and the code
/// would be lost. A JSON refusal is returned unchanged.
pub(crate) fn with_subject(error: String, subject: impl std::fmt::Display) -> String {
    if error.trim_start().starts_with('{') {
        error
    } else if error.contains(": ") {
        format!("{error}; {subject}")
    } else {
        format!("{error}: {subject}")
    }
}

/// Shared wording for direct world-maintenance refusals, including unowned worlds.
pub(crate) const WORLD_ADMIN_REQUIREMENT: &str = "the publisher identity or assigned world owner";

/// Encode the result of the live world-admin predicate without importing its context.
pub(crate) fn require_world_admin(
    admitted: bool,
    reducer: &str,
    sender: impl std::fmt::Display,
) -> Result<(), String> {
    if admitted {
        Ok(())
    } else {
        Err(format!(
            "{AUTH_DIRECT_CODE}: {reducer} requires {WORLD_ADMIN_REQUIREMENT}; sender {sender}"
        ))
    }
}

#[cfg(test)]
mod subject_tests {
    use super::with_subject;

    #[test]
    fn a_bare_code_stays_the_first_part() {
        assert_eq!(
            with_subject("driver_control_missing_token".into(), "session 5"),
            "driver_control_missing_token: session 5"
        );
    }

    #[test]
    fn a_text_with_a_code_part_keeps_its_form() {
        assert_eq!(
            with_subject("AUTH-CONTROL-001: r: body 1".into(), "pending 2"),
            "AUTH-CONTROL-001: r: body 1; pending 2"
        );
    }
}
