# SPDX-License-Identifier: MIT OR Apache-2.0

output "worm_audit_bucket_name" {
  description = "GCS Bucket Lock WORM audit log bucket name."
  value       = google_storage_bucket.worm_audit_logs.name
}

output "edge_app_bucket_name" {
  description = "GCS edge/WAF/application telemetry bucket name (90-day default TTL)."
  value       = google_storage_bucket.edge_app_logs.name
}

output "audit_cmek_key_id" {
  description = "Cloud KMS CMEK key resource ID encrypting both log buckets."
  value       = google_kms_crypto_key.audit_cmek.id
}

output "worm_retention_seconds" {
  description = "Configured WORM retention period in seconds."
  value       = var.audit_retention_days * 86400
}
