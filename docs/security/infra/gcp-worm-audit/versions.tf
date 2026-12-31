# SPDX-License-Identifier: MIT OR Apache-2.0

terraform {
  required_version = ">= 1.9.0"

  required_providers {
    google = {
      source  = "hashicorp/google"
      version = "~> 6.0"
    }
  }
}

provider "google" {
  project = var.audit_project_id
  region  = var.region
}
