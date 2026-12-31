# SPDX-License-Identifier: MIT OR Apache-2.0

variable "audit_project_id" {
  description = "Dedicated GCP project ID isolated from production workloads for WORM audit log archival."
  type        = string

  validation {
    condition     = can(regex("^[a-z][a-z0-9-]{4,28}[a-z0-9]$", var.audit_project_id))
    error_message = "audit_project_id must be a valid GCP project ID."
  }
}

variable "region" {
  description = "Japan ISMAP-eligible Google Cloud region for WORM audit storage and CMEK keys."
  type        = string
  default     = "asia-northeast1"

  validation {
    condition     = contains(["asia-northeast1", "asia-northeast2"], var.region)
    error_message = "region must be a Japan ISMAP-eligible region: asia-northeast1 or asia-northeast2."
  }
}

variable "bucket_prefix" {
  description = "Prefix for WORM audit log and edge application log GCS bucket names."
  type        = string
  default     = "sorane-audit"

  validation {
    condition     = can(regex("^[a-z0-9][a-z0-9-]{2,40}[a-z0-9]$", var.bucket_prefix))
    error_message = "bucket_prefix must use lowercase letters, digits, and hyphens."
  }
}

variable "lock_worm_policy" {
  description = "Lock the GCS Bucket Lock retention policy permanently. Keep false during initial dry-run validation; flipping to true is irreversible."
  type        = bool
  default     = false
}

variable "kms_protection_level" {
  description = "Cloud KMS protection level for the audit log CMEK key."
  type        = string
  default     = "HSM"

  validation {
    condition     = contains(["HSM", "SOFTWARE"], var.kms_protection_level)
    error_message = "kms_protection_level must be HSM or SOFTWARE."
  }
}

variable "writer_service_accounts" {
  description = "Workload-identity or Logpush writer service account emails granted append-only roles/storage.objectCreator."
  type        = list(string)
  default     = []
}

variable "auditor_group_email" {
  description = "Dedicated read-only auditor Google Group email granted roles/storage.objectViewer."
  type        = string

  validation {
    condition     = can(regex("^[^@\\s]+@[^@\\s]+\\.[^@\\s]+$", var.auditor_group_email))
    error_message = "auditor_group_email must be a valid email address."
  }
}

variable "audit_retention_days" {
  description = "Minimum WORM retention period for audit logs in days (SORANE-SEC-GL requires >= 1095 days / 3 years)."
  type        = number
  default     = 1095

  validation {
    condition     = var.audit_retention_days >= 1095
    error_message = "audit_retention_days must be at least 1095 days (3 years) per SORANE-SEC-GL SEC-SYS-13."
  }
}

variable "app_log_retention_days" {
  description = "Retention period for edge/WAF/application telemetry logs in days (SORANE-SEC-GL default: 90 days)."
  type        = number
  default     = 90

  validation {
    condition     = var.app_log_retention_days >= 90 && var.app_log_retention_days <= 365
    error_message = "app_log_retention_days must be between 90 and 365 days."
  }
}
