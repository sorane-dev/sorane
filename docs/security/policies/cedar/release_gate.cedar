// SPDX-License-Identifier: MIT OR Apache-2.0
// Sorane production release & key-operation Cedar policies (SORANE-SEC-GL DLV-08)

@id("POL-MAIN-RELEASE-GATE")
permit(
  principal,
  action in [Action::"MergeMain", Action::"PublishRelease", Action::"RotateKey"],
  resource
) when {
  principal.kind == "human" &&
  context.passkey_verified == true &&
  context.ci_all_gates_passed == true &&
  context.slsa_attestation_verified == true
};

@id("POL-FORBID-AI-PROD-MUTATION")
forbid(
  principal,
  action in [Action::"MergeMain", Action::"PublishRelease", Action::"RotateKey", Action::"DeleteAuditLog"],
  resource
) when {
  principal.kind == "ai_agent"
};
