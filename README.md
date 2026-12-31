# ColoaNAS

**English** · [Tiếng Việt](README.vi.md)

**A security-first NAS operating system for the Raspberry Pi 3, managed from a Rust web UI.** Flash the card, plug in a network cable and a USB disk, then open `https://<IP>:8443`. It is a complete OS image, not a set of packages for Raspberry Pi OS, and it is designed to run in 1 GB of RAM.

![ColoaNAS dashboard](docs/overview-en.png)

<details>
<summary>More screenshots</summary>

| Storage | Security |
|---|---|
| ![Storage page](docs/storage-en.png) | ![Security page](docs/security-en.png) |

![Dark theme](docs/overview-dark-en.png)

</details>

> [!NOTE]
> ColoaNAS is young. It boots and runs on a real Raspberry Pi 3B, but keep a second copy of anything important. The x86_64 ISO is built by CI and has not been tested on real PCs yet. The web UI is available in English and Vietnamese: it follows the browser language, and you can switch on the login page or in the user menu.

**[Download the latest release](../../releases/latest)** · [Report a vulnerability](SECURITY.md)

## Why "Coloa"?

[Cổ Loa](https://en.wikipedia.org/wiki/C%E1%BB%95_Loa_Citadel) is an ancient Vietnamese citadel whose surviving remains form three nested walls. ColoaNAS is built the same way:

```
 network ──► 1. firewall         nftables, on by default, private address ranges only
             2. web process      Rust, runs as an unprivileged user, never as root
             3. root helper      tiny, accepts a fixed list of validated operations
                      └──► your disks
```

A bug in the web server alone does not hand over root.

## Features

| Area | What you get |
|---|---|
| **Storage** | USB/SATA/NVMe disks, one-click initialise (GPT + ext4), mount, SMART health, automatic file system checks |
| **Files** | Web file manager with upload, download, rename and a 30-day trash |
| **Sharing** | SMB through the in-kernel `ksmbd` server with per-user read/write rights; NFS limited to chosen networks |
| **Network** | DHCP or static IP, nftables firewall. Risky changes undo themselves after 2 minutes unless you confirm them |
| **Updates** | Over the air from GitHub Releases, ed25519-signed, written to a spare A/B slot, rolled back if the new version is unhealthy |
| **Monitoring** | CPU, RAM, temperature, network and disk charts; alerts for full disks, SMART errors, heat and undervoltage |
| **Recovery** | Settings backup and restore; forgotten passwords are reset with a file on the SD card |

## Security

- **Privilege separation.** The root helper listens on a mode-0600 Unix socket, checks the caller's UID and re-validates every argument. No shell is ever invoked.
- **Read-only root file system.** Settings live on their own partition.
- **Signed updates.** The public key is built into the OS. The root helper refuses unsigned or altered bundles, even when they come from GitHub.
- **Hardened login.** argon2id password hashing, a 5-minute lockout after 5 failures, `HttpOnly; SameSite=Strict; Secure` cookies.
- **HTTPS by default** with a self-signed certificate made on the device, plus a strict CSP, HSTS and a required CSRF header.
- **Path confinement.** The file manager cannot leave the data disk; `..` and symlinks that point outside are blocked.
- **No remote shell.** No SSH, no telnet, and the root console login is locked.

## Install

### Raspberry Pi 3B

1. Download `coloanas-rpi3b-aarch64.img.xz` from [Releases](../../releases/latest).
2. Write it with Raspberry Pi Imager (*Use custom*) or balenaEtcher. **This erases the SD card.**
3. Connect Ethernet and a 5 V / 2.5 A power supply. Give 2.5" hard disks their own power through a powered USB hub.
4. The address appears on the HDMI screen and serial console, or look for the new device in your router:
   ```
   ==============================================================
     ColoaNAS  -  coloanas
   ==============================================================
     Open a web browser and connect to:
         https://192.168.1.42:8443/
   ```
5. Accept the self-signed certificate and **create the admin account straight away**.

### x86_64 PC (experimental)

Write `coloanas-x86_64.iso` to a USB stick and boot from it. It runs in RAM. To keep settings, create an ext4 partition labelled `coloanas-data` on any disk.

## Try the UI without hardware

Needs only Node.js. Data is simulated and no disk is touched.

```bash
node dev/mock-server.mjs   # http://localhost:8080, admin / coloanas123
```

## Under the hood

| Layer | Technology |
|---|---|
| Management daemon | Rust, axum, tokio, rustls, argon2, ed25519-dalek; one static musl binary |
| Web UI | Plain HTML, CSS and JavaScript embedded in the binary; no framework, no build step; translations in `frontend/i18n.js` |
| OS | Buildroot, BusyBox init, musl, ksmbd, nfs-utils, nftables, smartmontools, zram |
| Image | A/B root file systems, separate state partition |

To build it yourself on Linux or WSL2 (about 6 GB RAM and 15 GB disk):

```bash
BOARD=rpi3 bash scripts/build-image.sh       # or BOARD=x86_64
```

GitHub Actions runs the same script on every push to `main`. The build prerequisites, source layout and release procedure are in the [Vietnamese README](README.vi.md).

## Known limits

- Files deleted over SMB are gone at once; the trash covers the web file manager only.
- A Pi 3 cannot switch slots by itself if a new *kernel* panics during boot. Put the card in a PC and change `b` to `a` in `slot.txt` on the boot partition.
- Pi 3B Ethernet is 100 Mbit/s, so transfers top out around 11 MB/s.

## Coming from HeheNAS OS

The project was called HeheNAS OS before v1.2.0. Existing devices update as usual and keep their accounts and settings. A few internal names (`/var/lib/hehenas`, `hehenas.slot`, the update bundle's file name) stay so that old and new A/B slots understand each other.

## License

ColoaNAS is licensed under the [GNU AGPL v3.0](LICENSE) (`AGPL-3.0-only`). If you run a modified version that others use over a network, you must offer them its source code. The OS images also contain Linux, BusyBox and other packages under their own licenses.

---

An [ACE Cyber Security Lab](https://github.com/ACE-Cybersecurity-Lab) project. Bug reports and pull requests are welcome.
