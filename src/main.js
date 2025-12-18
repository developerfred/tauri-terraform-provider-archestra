const { invoke } = window.__TAURI__.core;

let apiKey = "";
const consoleOutput = document.getElementById("console-output");

const btnSetupInfra = document.getElementById("btn-setup-infra");
const btnGetKey = document.getElementById("btn-get-key");
const btnSetupDemo = document.getElementById("btn-setup-demo");
const btnTfInit = document.getElementById("btn-tf-init");
const btnTfPlan = document.getElementById("btn-tf-plan");
const btnTfApply = document.getElementById("btn-tf-apply");
const btnTfDestroy = document.getElementById("btn-tf-destroy");
const btnClearLog = document.getElementById("btn-clear-log");

const stepInfra = document.getElementById("step-infra");
const stepAuth = document.getElementById("step-auth");
const stepConfig = document.getElementById("step-config");
const stepTf = document.getElementById("step-tf");

const apiKeyContainer = document.getElementById("api-key-container");
const apiKeyDisplay = document.getElementById("api-key-display");

function log(message, type = "info") {
  const entry = document.createElement("div");
  entry.classList.add("log-entry", type);
  
  if (message.includes("\n")) {
      const pre = document.createElement("pre");
      pre.textContent = message;
      entry.appendChild(pre);
  } else {
      entry.textContent = message;
  }
  
  consoleOutput.appendChild(entry);
  consoleOutput.scrollTop = consoleOutput.scrollHeight;
}

function clearLog() {
  consoleOutput.innerHTML = "";
  log("Log cleared.", "system");
}

function setLoading(btn, isLoading) {
  if (isLoading) {
    btn.classList.add("loading");
    btn.disabled = true;
  } else {
    btn.classList.remove("loading");
    btn.disabled = false;
  }
}

function enableStep(stepElement, btnElement) {
  stepElement.classList.remove("disabled");
  if (btnElement) btnElement.disabled = false;
}

btnSetupInfra.addEventListener("click", async () => {
  setLoading(btnSetupInfra, true);
  log("Setting up infrastructure... This may take a while.", "system");
  
  try {
    const result = await invoke("setup_infrastructure");
    log(result, "success");
    enableStep(stepAuth, btnGetKey);
  } catch (error) {
    log(`Error: ${error}`, "error");
  } finally {
    setLoading(btnSetupInfra, false);
  }
});

btnGetKey.addEventListener("click", async () => {
  setLoading(btnGetKey, true);
  log("Authenticating and generating API key...", "system");
  
  try {
    const key = await invoke("get_api_key");
    apiKey = key;
    apiKeyDisplay.textContent = key;
    apiKeyContainer.classList.remove("hidden");
    log("API Key generated successfully.", "success");
    enableStep(stepConfig, btnSetupDemo);
  } catch (error) {
    log(`Error: ${error}`, "error");
  } finally {
    setLoading(btnGetKey, false);
  }
});

btnSetupDemo.addEventListener("click", async () => {
  setLoading(btnSetupDemo, true);
  log("Configuring Terraform demo files...", "system");
  
  try {
    const result = await invoke("setup_terraform_demo", { apiKey });
    log(result, "success");
    
    stepTf.classList.remove("disabled");
    btnTfInit.disabled = false;
    log("Ready for Terraform initialization.", "system");
  } catch (error) {
    log(`Error: ${error}`, "error");
  } finally {
    setLoading(btnSetupDemo, false);
  }
});

async function runTerraformCommand(command, btn, nextBtn) {
  setLoading(btn, true);
  log(`Running terraform ${command}...`, "system");
  
  try {
    const result = await invoke(`run_terraform_${command}`);
    log(result, "info");
    log(`Terraform ${command} completed successfully.`, "success");
    
    if (nextBtn) {
      nextBtn.disabled = false;
    }
  } catch (error) {
    log(`Error running terraform ${command}:`, "error");
    log(error, "error");
  } finally {
    setLoading(btn, false);
  }
}

btnTfInit.addEventListener("click", () => runTerraformCommand("init", btnTfInit, btnTfPlan));
btnTfPlan.addEventListener("click", () => runTerraformCommand("plan", btnTfPlan, btnTfApply));
btnTfApply.addEventListener("click", () => {
    runTerraformCommand("apply", btnTfApply, btnTfDestroy);
    btnTfDestroy.disabled = false; 
});
btnTfDestroy.addEventListener("click", () => runTerraformCommand("destroy", btnTfDestroy, null));

btnClearLog.addEventListener("click", clearLog);

log("Application ready.", "system");
