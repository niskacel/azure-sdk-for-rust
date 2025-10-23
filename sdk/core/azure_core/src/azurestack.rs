// Copyright (c) Microsoft Corporation. All rights reserved.
// Licensed under the MIT License.

//! Support for Azure Stack environments.

use std::env;

/// Environment variable name for configuring the API version for Azure Stack
pub const AZURESTACK_STORAGE_API_VERSION_ENV_VAR: &str = "AZURESTACK_STORAGE_API_VERSION";

/// Default API version to use for Azure Stack
pub const DEFAULT_AZURESTACK_API_VERSION: &str = "2019-07-07";

/// Returns the API version to use for Azure Stack if configured
/// via AZURESTACK_STORAGE_API_VERSION environment variable.
/// 
/// Returns:
/// - `None` if the environment variable is not set
/// - `Some(DEFAULT_AZURESTACK_API_VERSION)` if the environment variable is set to "*"
/// - `Some(version)` if the environment variable is set to a specific version
pub fn get_azurestack_api_version() -> Option<String> {
    match env::var(AZURESTACK_STORAGE_API_VERSION_ENV_VAR) {
        Ok(version) if version.is_empty() => None,
        Ok(version) if version == "*" => Some(DEFAULT_AZURESTACK_API_VERSION.to_string()),
        Ok(version) => Some(version),
        Err(_) => None,
    }
}

/// Applies the Azure Stack API version to the provided version string if configured.
/// 
/// # Arguments
/// 
/// * `current_version` - The current API version string
/// 
/// # Returns
/// 
/// The Azure Stack API version if configured, otherwise the current version
pub fn apply_azurestack_api_version(current_version: String) -> String {
    get_azurestack_api_version().unwrap_or(current_version)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    #[test]
    fn test_get_azurestack_api_version_empty_env_var() {
        env::remove_var(AZURESTACK_STORAGE_API_VERSION_ENV_VAR);
        assert_eq!(get_azurestack_api_version(), None);
    }

    #[test]
    fn test_get_azurestack_api_version_wildcard_returns_default() {
        env::set_var(AZURESTACK_STORAGE_API_VERSION_ENV_VAR, "*");
        assert_eq!(
            get_azurestack_api_version(),
            Some(DEFAULT_AZURESTACK_API_VERSION.to_string())
        );
        env::remove_var(AZURESTACK_STORAGE_API_VERSION_ENV_VAR);
    }

    #[test]
    fn test_get_azurestack_api_version_custom_version() {
        let custom_version = "2020-01-01";
        env::set_var(AZURESTACK_STORAGE_API_VERSION_ENV_VAR, custom_version);
        assert_eq!(
            get_azurestack_api_version(),
            Some(custom_version.to_string())
        );
        env::remove_var(AZURESTACK_STORAGE_API_VERSION_ENV_VAR);
    }

    #[test]
    fn test_apply_azurestack_api_version_no_env_var() {
        env::remove_var(AZURESTACK_STORAGE_API_VERSION_ENV_VAR);
        let current_version = "2025-11-05".to_string();
        assert_eq!(
            apply_azurestack_api_version(current_version.clone()),
            current_version
        );
    }

    #[test]
    fn test_apply_azurestack_api_version_with_env_var() {
        let azurestack_version = "2020-01-01";
        env::set_var(AZURESTACK_STORAGE_API_VERSION_ENV_VAR, azurestack_version);
        let current_version = "2025-11-05".to_string();
        assert_eq!(
            apply_azurestack_api_version(current_version),
            azurestack_version
        );
        env::remove_var(AZURESTACK_STORAGE_API_VERSION_ENV_VAR);
    }
}
