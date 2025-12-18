# Archestra Terraform Provider Demo

A desktop application to demonstrate and facilitate the use of the Archestra Terraform Provider. This application allows you to set up local Archestra infrastructure using Kind and Kubernetes, generate API keys, and execute Terraform commands interactively through an intuitive graphical interface.

## 📋 Prerequisites

Before using this application, ensure you have the following tools installed:

### Essential Tools
- **Node.js** (version 16 or higher)
- **Rust** (version 1.70 or higher)
- **Tauri CLI**: `npm install -g @tauri-apps/cli`

### For Local Setup (Kind)
- **Docker** (for running containers)
- **Kind** (Kubernetes in Docker): `brew install kind` (macOS) or [instructions for other OS](https://kind.sigs.k8s.io/docs/user/quick-start/)
- **kubectl**: `brew install kubectl` (macOS)
- **Helm**: `brew install helm` (macOS)

### For Terraform
- **Terraform** (version 1.0 or higher)

### For Development
- **VS Code** with extensions:
  - Tauri
  - rust-analyzer

## 🚀 Installation

1. **Clone the repository:**
   ```bash
   git clone https://github.com/developerfred/tauri-terraform-provider-archestra
   cd tauri-terraform-provider-archestra 
   ```

2. **Install dependencies:**
   ```bash
   npm install
   ```

3. **Configure the environment:**
   ```bash
   cp .env.example .env
   # Edit the .env file with your settings
   ```

4. **Run the application:**
   ```bash
   npm run tauri dev
   ```

To build for production:
```bash
npm run tauri build
```

## ⚙️ Configuration

### .env File

Create a `.env` file based on `.env.example`. Here are the main variables:

```bash
# ===================
# ARCHESTRA SETTINGS
# ===================

# For using a remote Archestra instance (optional)
# If defined, skips local infrastructure setup
ARCHESTRA_BASE_URL=https://api.archestra.com
ARCHESTRA_API_KEY=your-api-key-here

# ===================
# LOCAL INFRASTRUCTURE
# ===================

# Kind cluster settings
KIND_CLUSTER_NAME=archestra-demo
KIND_CONFIG_PATH=./kind-config.yaml

# Helm settings
HELM_REPO_NAME=archestra
HELM_REPO_URL=oci://europe-west1-docker.pkg.dev/friendly-path-465518-r6/archestra-public/helm-charts
HELM_CHART_NAME=archestra/archestra-platform
HELM_CHART_VERSION=1.0.4
HELM_VALUES_PATH=./values.yaml
HELM_NAMESPACE=archestra

# Port forwarding
KUBERNETES_SERVICE_NAME=archestra-backend
LOCAL_PORT=9000
SERVICE_PORT=30000

# ===================
# AUTHENTICATION
# ===================

# Credentials for Archestra login
ARCHESTRA_EMAIL=admin@example.com
ARCHESTRA_PASSWORD=password

# API Key settings
API_KEY_NAME=terraform-demo
API_KEY_EXPIRATION=604800

# ===================
# TERRAFORM SETTINGS
# ===================

# Directory where Terraform files will be created
TERRAFORM_DIR=terraform-demo

# Timeout for commands (in seconds)
COMMAND_TIMEOUT=300
```

### Alternative Configuration

If you already have an Archestra instance running, simply define `ARCHESTRA_BASE_URL` and `ARCHESTRA_API_KEY` in the `.env` file and the application will skip local infrastructure setup.

## 🎯 How to Use

### Basic Workflow

1. **Start the application** by running `npm run tauri dev`

2. **Set up infrastructure:**
   - Click "Setup Infrastructure"
   - The application will create a Kind cluster, install the Archestra Helm chart, and set up port forwarding

3. **Get API Key:**
   - Click "Get API Key"
   - The application will log in and generate an API key

4. **Configure Terraform files:**
   - Click "Setup Demo Files"
   - `provider.tf` and `team.tf` files will be created in the `terraform-demo` directory

5. **Execute Terraform commands:**
   - Init: Initializes the Terraform directory
   - Plan: Shows the execution plan
   - Apply: Applies the changes
   - Destroy: Removes all resources

### Using Terraform Standalone

You can also use the generated Terraform files independently of the application:

```bash
cd terraform-demo
terraform init
terraform plan
terraform apply
```

## 📁 Project Structure

```
tauri-terraform-provider-archestra /
├── src/                          # Frontend (HTML, CSS, JS)
│   ├── index.html
│   ├── main.js
│   └── styles.css
├── src-tauri/                    # Rust/Tauri Backend
│   ├── src/
│   │   ├── lib.rs               # Main application logic
│   │   └── main.rs
│   ├── Cargo.toml
│   └── tauri.conf.json
├── examples/                     # Standalone Terraform examples
│   ├── provider.tf
│   ├── team.tf
│   ├── variables.tf
│   └── terraform.tfvars.example
├── .env.example                  # Configuration example
├── package.json
└── README.md
```

## 🔧 Development

### Available Commands

```bash
# Development
npm run tauri dev          # Run in development mode
npm run tauri build        # Build for production

# Rust
cd src-tauri
cargo build                # Compile Rust code
cargo test                 # Run tests
```

### Architecture

The application follows a client-server architecture:

- **Frontend**: Vanilla HTML/CSS/JavaScript running in Tauri's WebView
- **Backend**: Rust with Tauri, executing system commands (Kind, Helm, kubectl, Terraform)
- **Communication**: IPC (Inter-Process Communication) between frontend and backend

## 📖 Terraform Examples

### Provider Configuration

```hcl
terraform {
  required_providers {
    archestra = {
      source = "archestra-ai/archestra"
    }
  }
}

provider "archestra" {
  base_url = "http://localhost:9000"
  api_key  = "your-api-key-here"
}
```

### Team Resource

```hcl
resource "archestra_team" "demo_team" {
  name        = "demo-team"
  description = "Demo team created with Terraform"

  members = [
    {
      user_id = "user-123"
      role    = "member"
    }
  ]
}
```

## 🐛 Troubleshooting

### Common Issues

1. **Kind cluster creation error:**
   ```
   ERROR: Failed to create kind cluster
   ```
   - Check if Docker is running
   - Ensure no port conflicts (port 9000)

2. **Authentication error:**
   ```
   ERROR: Failed to login
   ```
   - Check credentials in the `.env` file
   - Ensure the service is running on the correct port

3. **Terraform error:**
   ```
   ERROR: terraform init failed
   ```
   - Verify Terraform is installed
   - Ensure files were created correctly

### Logs and Debug

- All commands are logged in the application interface
- For more details, check the terminal logs where you ran `npm run tauri dev`
- Use `kubectl logs` to check Kubernetes pod logs

### Resetting the Environment

To clean everything and start fresh:

```bash
# Remove Kind cluster
kind delete clusters archestra-demo

# Remove generated files
rm -rf terraform-demo

# Remove session cookies
rm -f cookies.txt
```

## 🤝 Contributing

1. Fork the project
2. Create a feature branch (`git checkout -b feature/new-feature`)
3. Commit your changes (`git commit -am 'Add new feature'`)
4. Push to the branch (`git push origin feature/new-feature`)
5. Open a Pull Request

## 📄 License

This project is licensed under the MIT License. See the `LICENSE` file for more details.

## 📞 Support

- **Issues**: Open an issue on GitHub to report bugs or request features
- **Discussions**: Use GitHub Discussions for general questions
- **Documentation**: Check the [official Archestra documentation](https://docs.archestra.com)

---

**Note**: This application is a demonstration of the Archestra Terraform Provider and should not be used in production environments without proper security validations.
