// Test to verify Azure Stack integration in Rust SDK
// This demonstrates that the Azure Stack API version function is properly integrated

use std::env;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_azurestack_api_version_application() {
        // Test that the apply_azurestack_api_version function works correctly
        
        // Case 1: No AZURE_CLOUD environment variable set (default behavior)
        env::remove_var("AZURE_CLOUD");
        let original_version = "2025-11-05";
        let result = azure_core::azurestack::apply_azurestack_api_version(String::from(original_version));
        assert_eq!(result, original_version, "Should return original version when not Azure Stack");
        
        // Case 2: AZURE_CLOUD set to AzureStack
        env::set_var("AZURE_CLOUD", "AzureStack");
        let result = azure_core::azurestack::apply_azurestack_api_version(String::from(original_version));
        assert_eq!(result, "2019-02-02", "Should return Azure Stack version when AZURE_CLOUD=AzureStack");
        
        // Case 3: AZURE_CLOUD set to something else
        env::set_var("AZURE_CLOUD", "AzurePublic");
        let result = azure_core::azurestack::apply_azurestack_api_version(String::from(original_version));
        assert_eq!(result, original_version, "Should return original version when not Azure Stack");
        
        // Clean up
        env::remove_var("AZURE_CLOUD");
    }

    #[test]
    fn test_azurestack_environment_variable_cases() {
        // Test case sensitivity and various values
        let original_version = "2023-01-01";
        
        // Test case sensitivity - should be exact match
        env::set_var("AZURE_CLOUD", "azurestack");
        let result = azure_core::azurestack::apply_azurestack_api_version(String::from(original_version));
        assert_eq!(result, original_version, "Should be case sensitive - azurestack != AzureStack");
        
        env::set_var("AZURE_CLOUD", "AZURESTACK");
        let result = azure_core::azurestack::apply_azurestack_api_version(String::from(original_version));
        assert_eq!(result, original_version, "Should be case sensitive - AZURESTACK != AzureStack");
        
        // Test exact match
        env::set_var("AZURE_CLOUD", "AzureStack");
        let result = azure_core::azurestack::apply_azurestack_api_version(String::from(original_version));
        assert_eq!(result, "2019-02-02", "Should match exactly AzureStack");
        
        // Clean up
        env::remove_var("AZURE_CLOUD");
    }

    #[test]
    fn test_azurestack_api_version_consistency() {
        // Test that the Azure Stack API version is consistently returned
        env::set_var("AZURE_CLOUD", "AzureStack");
        
        let versions = vec!["2020-10-02", "2021-12-02", "2023-01-03", "2025-11-05"];
        
        for version in versions {
            let result = azure_core::azurestack::apply_azurestack_api_version(String::from(version));
            assert_eq!(result, "2019-02-02", "Azure Stack should always return 2019-02-02 regardless of input version");
        }
        
        // Clean up
        env::remove_var("AZURE_CLOUD");
    }
}
