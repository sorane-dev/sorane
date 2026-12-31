# SPDX-License-Identifier: MIT OR Apache-2.0
# Sorane Stack WORM Audit Log Archival (SORANE-SEC-GL SEC-SYS-13 / DLV-09)
#
# Separation of Duties (SoD):
#   - Writers (Cloudflare Logpush / GCP / AWS exporters): roles/storage.objectCreator ONLY (append-only).
#   - Auditors (independent review group): roles/storage.objectViewer ONLY (read-only).
#   - Bucket Lock retention_policy is incompatible with object versioning; versioning is intentionally omitted.

data "google_storage_project_service_account" "gcs_account" {
  project = var.audit_project_id
}

resource "google_kms_key_ring" "audit_ring" {
  name     = "${var.bucket_prefix}-ring"
  location = var.region
  project  = var.audit_project_id
}

resource "google_kms_crypto_key" "audit_cmek" {
  name            = "${var.bucket_prefix}-cmek"
  key_ring        = google_kms_key_ring.audit_ring.id
  purpose         = "ENCRYPT_DECRYPT"
  rotation_period = "7776000s" # 90 days

  version_template {
    algorithm        = "GOOGLE_SYMMETRIC_ENCRYPTION"
    protection_level = var.kms_protection_level
  }

  lifecycle {
    prevent_destroy = true
  }
}

resource "google_kms_crypto_key_iam_member" "gcs_cmek_encrypter_decrypter" {
  crypto_key_id = google_kms_crypto_key.audit_cmek.id
  role          = "roles/cloudkms.cryptoKeyEncrypterDecrypter"
  member        = "serviceAccount:${data.google_storage_project_service_account.gcs_account.email_address}"
}

resource "google_storage_bucket" "worm_audit_logs" {
  name                        = "${var.bucket_prefix}-worm-${var.audit_project_id}"
  project                     = var.audit_project_id
  location                    = var.region
  storage_class               = "STANDARD"
  force_destroy               = false
  uniform_bucket_level_access = true
  public_access_prevention    = "enforced"

  encryption {
    default_kms_key_name = google_kms_crypto_key.audit_cmek.id
  }

  retention_policy {
    retention_period = var.audit_retention_days * 86400
    is_locked        = var.lock_worm_policy
  }

  lifecycle_rule {
    action {
      type = "AbortIncompleteMultipartUpload"
    }
    condition {
      age = 7
    }
  }

  labels = {
    sorane_component = "worm-audit"
    classification   = "confidential"
    retention_years  = "3"
  }

  depends_on = [google_kms_crypto_key_iam_member.gcs_cmek_encrypter_decrypter]
}

resource "google_storage_bucket" "edge_app_logs" {
  name                        = "${var.bucket_prefix}-edge-app-${var.audit_project_id}"
  project                     = var.audit_project_id
  location                    = var.region
  storage_class               = "STANDARD"
  force_destroy               = false
  uniform_bucket_level_access = true
  public_access_prevention    = "enforced"

  encryption {
    default_kms_key_name = google_kms_crypto_key.audit_cmek.id
  }

  lifecycle_rule {
    action {
      type = "AbortIncompleteMultipartUpload"
    }
    condition {
      age = 7
    }
  }

  lifecycle_rule {
    action {
      type = "Delete"
    }
    condition {
      age = var.app_log_retention_days
    }
  }

  labels = {
    sorane_component = "edge-app-telemetry"
    classification   = "internal"
    retention_days   = tostring(var.app_log_retention_days)
  }

  depends_on = [google_kms_crypto_key_iam_member.gcs_cmek_encrypter_decrypter]
}

# Append-only writer access (never grant delete/overwrite/admin permissions).
resource "google_storage_bucket_iam_member" "worm_writers" {
  for_each = toset(var.writer_service_accounts)
  bucket   = google_storage_bucket.worm_audit_logs.name
  role     = "roles/storage.objectCreator"
  member   = "serviceAccount:${each.value}"
}

resource "google_storage_bucket_iam_member" "app_writers" {
  for_each = toset(var.writer_service_accounts)
  bucket   = google_storage_bucket.edge_app_logs.name
  role     = "roles/storage.objectCreator"
  member   = "serviceAccount:${each.value}"
}

# Independent read-only auditor access.
resource "google_storage_bucket_iam_member" "worm_auditors" {
  bucket = google_storage_bucket.worm_audit_logs.name
  role   = "roles/storage.objectViewer"
  member = "group:${var.auditor_group_email}"
}

resource "google_storage_bucket_iam_member" "app_auditors" {
  bucket = google_storage_bucket.edge_app_logs.name
  role   = "roles/storage.objectViewer"
  member = "group:${var.auditor_group_email}"
}

# Cloud Audit Logs for the audit bucket and KMS key itself.
resource "google_project_iam_audit_config" "storage_audit" {
  project = var.audit_project_id
  service = "storage.googleapis.com"

  audit_log_config {
    log_type = "ADMIN_READ"
  }
  audit_log_config {
    log_type = "DATA_READ"
  }
  audit_log_config {
    log_type = "DATA_WRITE"
  }
}

resource "google_project_iam_audit_config" "kms_audit" {
  project = var.audit_project_id
  service = "cloudkms.googleapis.com"

  audit_log_config {
    log_type = "ADMIN_READ"
  }
  audit_log_config {
    log_type = "DATA_READ"
  }
  audit_log_config {
    log_type = "DATA_WRITE"
  }
}
