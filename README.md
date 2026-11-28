<h1 align="center">Colima Pro - Local Container Runtime for Windows 10/11</h1>

<p align="center"><i>Colima Pro runs Docker and Kubernetes workloads inside a lightweight managed VM on Windows 10/11, driven from PowerShell or the tray. This page covers requirements, configuration paths, CLI flags, engine modes, shortcuts, and fixes for common WSL2 and Hyper-V failures.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-2ea44f?style=flat&labelColor=1f2328" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Colima Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://rudi-zielinski.github.io/colima-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#backend-comparison">Backend Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Colima Pro packages a guest Linux runtime, a Docker Engine daemon, and a single-node Kubernetes distribution behind one Windows service and one CLI. Developers, CI runners, and platform admins use it to build images and test manifests without provisioning a full VM stack by hand.

### What It Does

Provisions and supervises a Linux VM through WSL2 or Hyper-V, forwards the Docker socket to `\\.\pipe\colima-pro`, and exposes `docker`, `kubectl`, and `colima-pro` shims on `PATH`. Start, stop, reset, and snapshot the runtime from a single command surface.

### Who It Is For

Backend and platform engineers who need a reproducible local container host, Windows admins scripting runtime lifecycle in PowerShell, and CI operators running Docker builds on Windows agents without nested virtualization overhead beyond what the host already provides.

### What Ships in the Build

The `colima-pro` CLI and `colimactl` helper, a signed Windows service, Docker CLI and Compose v2 shims, `kubectl`, the tray applet, default provisioning templates, and a diagnostic collector invoked with `colima-pro doctor --bundle`.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 21H2 (build 19044) | Windows 11 23H2 or later |
| CPU | x86-64, 2 cores, SLAT enabled | 4 cores or more, VT-x/AMD-V exposed to guest |
| RAM | 4 GB host | 16 GB host, 8 GB guest allocation |
| GPU or display | Any display adapter, 1024x768 | DirectX 12 capable adapter for GUI container tooling |
| Storage | 20 GB free on system volume | 60 GB free on an SSD, plus 40 GB for image layers |
| Virtualization backend | WSL2 with `VirtualMachinePlatform` enabled | WSL2 with Hyper-V fallback configured and `vmcompute` running |

## Key Features

* **Dual Backend Switching** , moves a running profile between WSL2 and Hyper-V with `colima-pro backend set` and a service restart.
* **Kubernetes Toggle** , enables a single-node cluster with `colima-pro kubernetes start` and writes a merged kubeconfig to `%USERPROFILE%\.kube\config`.
* **Named Profiles** , keeps isolated Docker and Kubernetes state per profile under `%LOCALAPPDATA%\ColimaPro\profiles`.
* **Socket Forwarding** , publishes the Docker API at a Windows named pipe and an optional localhost TCP endpoint for IDE plugins.
* **Snapshot and Restore** , captures a running VM state with `colima-pro snapshot save` and rolls back in under a minute on SSD.
* **BuildKit Cache Sharing** , persists the BuildKit cache across restarts inside the profile disk image.
* **PowerShell Autocompletion** , installs completions via `colima-pro completion powershell | Out-String | Invoke-Expression`.
* **Diagnostic Bundling** , collects logs, service state, and WSL2 version data into a single zip through `colima-pro doctor --bundle`.

## Configuration

| Path | Purpose |
|---|---|
| `%LOCALAPPDATA%\ColimaPro\config.yaml` | Primary user configuration for profiles, backend, and resources |
| `%LOCALAPPDATA%\ColimaPro\profiles\<name>\` | Per-profile VM disk, snapshots, and engine state |
| `%APPDATA%\ColimaPro\logs\` | CLI and service log rotation, 10 files at 20 MB |
| `%PROGRAMDATA%\ColimaPro\service\` | Service registration metadata and machine-wide defaults |
| `%USERPROFILE%\.colima-pro\` | User-level shim links and kubeconfig merge fragments |
| `%USERPROFILE%\.docker\config.json` | Docker CLI credentials and context registry entries |

| Setting | Default | Notes |
|---|---|---|
| `backend` | `wsl2` | Valid values `wsl2` or `hyperv`; requires service restart on change |
| `vm.cpus` | `2` | Capped by host logical processors minus one |
| `vm.memory` | `4GiB` | Integer GiB only; guest may reject below 2 GiB |
| `vm.disk` | `60GiB` | Sparse VHDX or ext4 image depending on backend |
| `kubernetes.enabled` | `false` | Cluster provisioning adds roughly 90 seconds to first start |
| `update.channel` | `stable` | `stable`, `beta`, or `pinned:<version>` |
| `log.level` | `info` | `debug`, `info`, `warn`, `error`; debug increases log volume sharply |

## Backend Comparison

| Backend | Cold start | Idle RAM (host) | Host-to-guest filesystem throughput | Best for |
|---|---|---|---|---|
| WSL2 | 8 to 14 s | 1.2 to 1.8 GB | 380 to 620 MB/s on NTFS | Daily development, bind mounts, fastest iteration |
| Hyper-V | 22 to 35 s | 2.1 to 2.9 GB | 210 to 340 MB/s on NTFS | Corporate policy hosts, strict network isolation |
| WSL2 with Kubernetes | 14 to 22 s | 1.9 to 2.7 GB | 360 to 580 MB/s | Manifest testing and local cluster work |
| Hyper-V with Kubernetes | 28 to 45 s | 2.8 to 3.6 GB | 200 to 320 MB/s | Air-gapped CI agents and lab environments |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Open tray menu | `Ctrl+Alt+C` |
| Start active profile | `Ctrl+Alt+S` |
| Stop active profile | `Ctrl+Alt+X` |
| Open profile terminal | `Ctrl+Alt+T` |
| Copy Docker pipe path | `Ctrl+Alt+D` |
| Open logs folder | `Ctrl+Alt+L` |
| Toggle Kubernetes | `Ctrl+Alt+K` |
| Run diagnostic bundle | `Ctrl+Alt+B` |
| Open settings in editor | `Ctrl+Alt+,` |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `--profile` | name | Selects the profile for the invoked command |
| `--backend` | `wsl2` or `hyperv` | Overrides the configured virtualization backend |
| `--cpu` | integer | Sets guest vCPU count for start and resize |
| `--memory` | size such as `6GiB` | Sets guest memory allocation |
| `--disk` | size such as `80GiB` | Sets or grows the profile disk image |
| `--kubernetes` | none | Provisions the single-node cluster on start |
| `--socket` | path or `tcp://` URL | Overrides Docker API exposure |
| `--log-level` | `debug`, `info`, `warn`, `error` | Sets CLI verbosity for the current invocation |

```
colima-pro start --profile dev --backend wsl2 --cpu 4 --memory 8GiB --kubernetes
```

| Exit Code | Meaning |
|---|---|
| `0` | Command completed successfully |
| `2` | Invalid flag or configuration parse failure |
| `4` | Backend unavailable, WSL2 or Hyper-V not ready |
| `5` | Guest provisioning or engine start failure |
| `7` | Snapshot restore failed or image corrupt |

## Troubleshooting

### WSL2 backend fails to start with `WslRegisterDistribution failed`

The service cannot register the guest distribution, usually because `VirtualMachinePlatform` or the WSL kernel is stale.

1. Run `wsl --update` and confirm the reported version is 2.0 or later.
2. Verify `VirtualMachinePlatform` and `Windows Subsystem for Linux` are enabled in `OptionalFeatures.exe`.
3. Run `colima-pro backend repair` to re-register the guest image.
4. Restart the `Colima Pro Service` from `services.msc` and retry `colima-pro start`.

### Docker commands return `open //./pipe/colima-pro: Access is denied`

The named pipe exists but the current user lacks ACL access, common after an installer re-run or domain policy change.

1. Confirm the service account is `NT AUTHORITY\LocalSystem` and the pipe exists with `Get-ChildItem \\.\pipe\ | Where-Object Name -like 'colima-pro*'`.
2. Re-apply pipe ACLs by running `colima-pro socket repair --profile <name>` from an elevated prompt.
3. Sign out and back in so the refreshed group token propagates.
4. Verify with `docker context ls` that the `colima-pro` context is active.

### Kubernetes cluster is stuck at `Waiting for API server`

The control plane container started but `kubeconfig` merging or port binding failed.

1. Run `colima-pro kubernetes logs --profile <name>` and inspect API server startup errors.
2. Check that `%USERPROFILE%\.kube\config` is writable and not locked by another context manager.
3. Run `colima-pro kubernetes reset` then `colima-pro kubernetes start` to reprovision.
4. Switch to the Hyper-V backend temporarily if WSL2 networking keeps resetting the API port.

### Hyper-V backend start fails with `Virtual machine could not be started because memory is insufficient`

Host memory reservations conflict with other VMs or Hyper-V default settings.

1. Confirm free host memory exceeds the configured `vm.memory` value plus 2 GiB overhead.
2. Lower the profile memory with `colima-pro resize --memory 4GiB`.
3. Disable Dynamic Memory on conflicting Hyper-V VMs via `Set-VM -DynamicMemory $false`.
4. Restart the `Hyper-V Virtual Machine Management` service and retry.

## FAQ

### Does Colima Pro replace Docker Desktop, or can both run simultaneously?

It can coexist, but both contend for the `docker` context and named pipe namespaces. Set the Colima Pro context active with `docker context use colima-pro` and stop Docker Desktop before starting profiles that expose the default pipe.

### How do I move an existing profile between WSL2 and Hyper-V without losing images?

Use `colima-pro snapshot save --profile <name>` on the source backend, change `backend` in `config.yaml`, run `colima-pro backend set <new>`, then `colima-pro snapshot restore` into the same profile name. Image layers and BuildKit cache survive; running containers do not.

### Can Kubernetes and Docker Engine bind mounts share host paths on Windows?

Bind mounts work only when the host path is under a drive shared with the guest. WSL2 shares all fixed drives by default; Hyper-V requires explicit SMB or `Set-VMDrive` sharing. Use named volumes for anything outside shared roots.

## Notes

Colima Pro is an independent product. Docker, Kubernetes, and Hyper-V are trademarks of their respective owners; Windows and WSL2 are Microsoft marks. Feature availability tracks the installed release channel.