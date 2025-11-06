use std::path::PathBuf;
use tempfile::NamedTempFile;
use tokio::io::AsyncWriteExt;
use vector::http::Auth;
use vector_lib::sensitive_string::SensitiveString;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Testing bearer token file functionality...");

    // Test 1: File-based token reading
    let mut temp_file = NamedTempFile::new()?;
    let test_token = "test-bearer-token-123";
    temp_file.write_all(test_token.as_bytes())?;
    temp_file.flush()?;

    let auth = Auth::Bearer {
        token: None,
        bearer_token_file: Some(temp_file.path().to_path_buf()),
    };

    // Validate configuration
    auth.validate_bearer_config()?;
    println!("✓ Configuration validation passed");

    // Initialize file token
    auth.initialize_file_token().await?;
    println!("✓ File token initialization passed");

    // Get token synchronously
    let retrieved_token = auth.get_bearer_token_sync()?;
    assert_eq!(retrieved_token, test_token);
    println!("✓ Token retrieval passed: {}", retrieved_token);

    // Test 2: Priority - static token over file
    let static_token = "static-token";
    let auth_with_both = Auth::Bearer {
        token: Some(SensitiveString::new(static_token.to_string())),
        bearer_token_file: Some(temp_file.path().to_path_buf()),
    };

    auth_with_both.initialize_file_token().await?;
    let priority_token = auth_with_both.get_bearer_token_sync()?;
    assert_eq!(priority_token, static_token);
    println!("✓ Token priority test passed: static token takes precedence");

    // Test 3: Configuration validation errors
    let invalid_auth = Auth::Bearer {
        token: None,
        bearer_token_file: None,
    };

    match invalid_auth.validate_bearer_config() {
        Err(_) => println!("✓ Invalid configuration properly rejected"),
        Ok(_) => panic!("Invalid configuration should have been rejected"),
    }

    println!("\n🎉 All tests passed! Bearer token file functionality is working correctly.");
    Ok(())
}
