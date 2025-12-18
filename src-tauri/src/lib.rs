// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn setup_infrastructure() -> Result<String, String> {
    // Check if environment variables are set for remote connection
    if std::env::var("ARCHESTRA_BASE_URL").is_ok() && std::env::var("ARCHESTRA_API_KEY").is_ok() {
        return Ok("Using remote Archestra infrastructure from environment variables".to_string());
    }

    use std::process::Command;

    // Clean up any existing cluster
    let _ = Command::new("kind")
        .args(&["delete", "clusters", "archestra-demo"])
        .output();

    // Create Kind cluster
    let output = Command::new("kind")
        .args(&["create", "cluster", "--name", "archestra-demo", "--config", "/Volumes/Codingsh/Archestra/terraform/.github/kind.yaml"])
        .output()
        .map_err(|e| format!("Failed to create kind cluster: {}", e))?;

    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).to_string());
    }

    // Add Helm repo
    let output = Command::new("helm")
        .args(&["repo", "add", "archestra", "oci://europe-west1-docker.pkg.dev/friendly-path-465518-r6/archestra-public/helm-charts"])
        .output()
        .map_err(|e| format!("Failed to add helm repo: {}", e))?;

    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).to_string());
    }

    // Update repo
    let output = Command::new("helm")
        .args(&["repo", "update"])
        .output()
        .map_err(|e| format!("Failed to update helm repo: {}", e))?;

    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).to_string());
    }

    // Install Archestra
    let output = Command::new("helm")
        .args(&["install", "archestra", "archestra/archestra-platform",
                "--version", "1.0.4",
                "--values", "/Volumes/Codingsh/Archestra/terraform/.github/values-ci.yaml",
                "--namespace", "archestra",
                "--create-namespace",
                "--wait"])
        .output()
        .map_err(|e| format!("Failed to install archestra: {}", e))?;

    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).to_string());
    }

    // Start port-forward in background
    Command::new("kubectl")
        .args(&["port-forward", "-n", "archestra", "svc/archestra-backend", "9000:30000"])
        .spawn()
        .map_err(|e| format!("Failed to start port-forward: {}", e))?;

    Ok("Infrastructure setup completed successfully".to_string())
}

#[tauri::command]
fn get_api_key() -> Result<String, String> {
    use std::process::Command;

    // Login to get cookies
    let output = Command::new("curl")
        .args(&["-c", "cookies.txt", "-b", "cookies.txt",
                "-X", "POST", "http://localhost:9000/api/auth/sign-in/email",
                "-H", "Content-Type: application/json",
                "-H", "Origin: http://localhost:3000",
                "-d", "{\"email\":\"admin@example.com\",\"password\":\"password\"}"])
        .output()
        .map_err(|e| format!("Failed to login: {}", e))?;

    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).to_string());
    }

    // Create API key
    let output = Command::new("curl")
        .args(&["-b", "cookies.txt",
                "-X", "POST", "http://localhost:9000/api/auth/api-key/create",
                "-H", "Content-Type: application/json",
                "-H", "Origin: http://localhost:3000",
                "-d", "{\"name\":\"terraform-demo\",\"expiresIn\":604800}"])
        .output()
        .map_err(|e| format!("Failed to create API key: {}", e))?;

    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).to_string());
    }

    let response = String::from_utf8_lossy(&output.stdout);
    // Parse JSON to get the key
    if let Some(key_start) = response.find("\"key\":\"") {
        if let Some(key_end) = response[key_start + 7..].find("\"") {
            let api_key = &response[key_start + 7..key_start + 7 + key_end];
            return Ok(api_key.to_string());
        }
    }

    Err("Failed to parse API key from response".to_string())
}

#[tauri::command]
fn setup_terraform_demo(api_key: &str) -> Result<String, String> {
    use std::fs;

    // Create demo directory
    fs::create_dir_all("terraform-demo").map_err(|e| format!("Failed to create demo dir: {}", e))?;

    // Change to demo dir
    std::env::set_current_dir("terraform-demo").map_err(|e| format!("Failed to cd: {}", e))?;

    // Create provider.tf
    let provider_content = format!(r#"terraform {{
  required_providers {{
    archestra = {{
      source = "archestra-ai/archestra"
    }}
  }}
}}

provider "archestra" {{
  base_url = "http://localhost:9000"
  api_key  = "{}"
}}"#, api_key);

    fs::write("provider.tf", provider_content).map_err(|e| format!("Failed to write provider.tf: {}", e))?;

    // Create team.tf
    let team_content = r#"resource "archestra_team" "demo_team" {
  name        = "demo-team"
  description = "Terraform Provider demo team"

  members = [
    {
      user_id = "user-123"  # Replace with real ID if available
      role    = "member"
    }
  ]
}"#;

    fs::write("team.tf", team_content).map_err(|e| format!("Failed to write team.tf: {}", e))?;

    Ok("Terraform demo setup completed".to_string())
}

#[tauri::command]
fn run_terraform_init() -> Result<String, String> {
    use std::process::Command;

    let output = Command::new("terraform")
        .args(&["init"])
        .current_dir("terraform-demo")
        .output()
        .map_err(|e| format!("Failed to run terraform init: {}", e))?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}

#[tauri::command]
fn run_terraform_plan() -> Result<String, String> {
    use std::process::Command;

    let output = Command::new("terraform")
        .args(&["plan"])
        .current_dir("terraform-demo")
        .output()
        .map_err(|e| format!("Failed to run terraform plan: {}", e))?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}

#[tauri::command]
fn run_terraform_apply() -> Result<String, String> {
    use std::process::Command;

    let output = Command::new("terraform")
        .args(&["apply", "-auto-approve"])
        .current_dir("terraform-demo")
        .output()
        .map_err(|e| format!("Failed to run terraform apply: {}", e))?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}

#[tauri::command]
fn run_terraform_destroy() -> Result<String, String> {
    use std::process::Command;

    let output = Command::new("terraform")
        .args(&["destroy", "-auto-approve"])
        .current_dir("terraform-demo")
        .output()
        .map_err(|e| format!("Failed to run terraform destroy: {}", e))?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, setup_infrastructure, get_api_key, setup_terraform_demo, run_terraform_init, run_terraform_plan, run_terraform_apply, run_terraform_destroy])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
