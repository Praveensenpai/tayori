#!/usr/bin/env bash
set -euo pipefail
IFS=$'\n\t'

# ==============================================================================
# ✉️ 便り (Tayori) One-Liner Installer
# ==============================================================================

REPO="Praveensenpai/tayori"
INSTALL_DIR="${HOME}/.local/bin"
SKILL_NAME="tayori"

echo -e "\033[1;36m==>\033[0m \033[1mInstalling 便り (Tayori) Telegram Notifier & Agent Dispatcher...\033[0m"

# 1. Architecture Detection
ARCH=$(uname -m)
case "${ARCH}" in
    x86_64)
        TARGET="x86_64-unknown-linux-gnu"
        ;;
    aarch64|arm64)
        TARGET="aarch64-unknown-linux-gnu"
        ;;
    *)
        echo -e "\033[1;31mError: Unsupported architecture: ${ARCH}\033[0m" >&2
        exit 1
        ;;
esac

# 2. Download Release Binary
TMP_DIR=$(mktemp -d)
trap 'rm -rf "${TMP_DIR}"' EXIT

ARCHIVE_NAME="tayori-${TARGET}.tar.gz"
DOWNLOAD_URL="https://github.com/${REPO}/releases/latest/download/${ARCHIVE_NAME}"

echo -e "  \033[1;34m↓\033[0m Downloading ${ARCHIVE_NAME}..."
if curl -fsSL "${DOWNLOAD_URL}" -o "${TMP_DIR}/${ARCHIVE_NAME}"; then
    tar -xzf "${TMP_DIR}/${ARCHIVE_NAME}" -C "${TMP_DIR}"
    mkdir -p "${INSTALL_DIR}"
    install -m 755 "${TMP_DIR}/tayori" "${INSTALL_DIR}/tayori"
    echo -e "  \033[1;32m✔\033[0m Installed tayori binary to ${INSTALL_DIR}/tayori"
else
    echo -e "  \033[1;33m⚠ Pre-built release not found, checking build options...\033[0m"
    if [ -f "./Cargo.toml" ] && grep -q 'name = "tayori"' ./Cargo.toml; then
        echo -e "  \033[1;34m⚡\033[0m Local repository detected, installing via cargo install --path . --force ..."
        cargo install --path . --root "${HOME}/.local" --force
    elif command -v cargo >/dev/null 2>&1; then
        cargo install --git "https://github.com/${REPO}.git" --root "${HOME}/.local" --force
    else
        echo -e "\033[1;31mError: Failed to download pre-built binary and cargo is not installed.\033[0m" >&2
        exit 1
    fi
fi

# 3. Path Verification
if [[ ":${PATH}:" != *":${INSTALL_DIR}:"* ]]; then
    echo -e "  \033[1;33mℹ Note: ${INSTALL_DIR} is not in your PATH. Add it to ~/.bashrc:\033[0m"
    echo "    export PATH=\"\${HOME}/.local/bin:\${PATH}\""
fi

# 4. Karakuri Skill Installation Check
KARAKURI_DIR="${HOME}/karakuri"
if [ ! -d "${KARAKURI_DIR}" ] && command -v karakuri >/dev/null 2>&1; then
    KARAKURI_BIN=$(command -v karakuri)
    KARAKURI_DIR=$(dirname "$(dirname "${KARAKURI_BIN}")")/karakuri
fi

SKILL_SRC="${TMP_DIR}/skills/tayori"
mkdir -p "${SKILL_SRC}"

cat << 'SKILL_EOF' > "${SKILL_SRC}/SKILL.md"
---
name: tayori
description: >-
  Sends aesthetic Telegram notifications, approval requests, and completion notices to the user's phone via Tayori (便り).
  Use 'tayori ask' when awaiting user approval or asking critical questions, 'tayori done' when a task finishes,
  and 'tayori alert' for important warnings or errors.
---

# `tayori` (便り) Notification Skill

Integrates AI coding assistants with Telegram notifications via the `tayori` CLI.

## When to Use
- **Awaiting Approval**: When pausing for human confirmation before running destructive actions or major migrations.
- **Task Milestones & Completion**: When finishing a multi-step task, build, or release so the user knows immediately.
- **Errors & Warnings**: High-priority errors that need immediate user attention.

## Usage

```bash
# 1. Ask for approval
tayori ask "I have prepared the migration. Should I proceed with deploying?"

# 2. Notify task completion
tayori done "Release v1.0 successfully published and CI is green!"

# 3. Send warning or error alert
tayori alert "Database connection failed after 3 retries" --level error

# 4. Pipe command output
cargo test 2>&1 | tayori pipe --title "Cargo Test"
```
SKILL_EOF

if [ -d "${KARAKURI_DIR}/skills" ]; then
    TARGET_SKILL_DIR="${KARAKURI_DIR}/skills/ai-agents/tayori"
    mkdir -p "${TARGET_SKILL_DIR}"
    cp "${SKILL_SRC}/SKILL.md" "${TARGET_SKILL_DIR}/SKILL.md"
    echo -e "  \033[1;32m✔\033[0m Karakuri detected at ${KARAKURI_DIR} — installed tayori skill into Karakuri"
else
    echo -e "  \033[1;33mℹ Karakuri not found — skipping skill installation into Karakuri\033[0m"
fi

# 5. Direct Antigravity / Agent Environment Skill Installation (if present)
GEMINI_SKILLS="${HOME}/.gemini/config/skills"
if [ -d "${GEMINI_SKILLS}" ]; then
    mkdir -p "${GEMINI_SKILLS}/tayori"
    cp "${SKILL_SRC}/SKILL.md" "${GEMINI_SKILLS}/tayori/SKILL.md"
    echo -e "  \033[1;32m✔\033[0m Installed tayori skill into ${GEMINI_SKILLS}/tayori"
fi

# 6. Interactive Bot Setup & Verification
if [ "${TAYORI_NO_CONFIG:-0}" != "1" ]; then
    TTY_DEV=""
    if [ -t 0 ]; then
        TTY_DEV="/dev/stdin"
    elif [ -r /dev/tty ]; then
        TTY_DEV="/dev/tty"
    fi

    if [ -n "${TTY_DEV}" ]; then
        CONFIG_FILE="${HOME}/.config/tayori/config.toml"
        echo ""
        if [ -f "${CONFIG_FILE}" ] && grep -q 'bot_token' "${CONFIG_FILE}" 2>/dev/null; then
            echo -e "  \033[1;32m✔\033[0m Found existing Tayori configuration at ${CONFIG_FILE}"
            read -r -p "  Do you want to reconfigure Telegram bot settings? [y/N] " RECONFIG < "${TTY_DEV}" || RECONFIG="n"
            if [[ "${RECONFIG}" =~ ^[Yy]$ ]]; then
                "${INSTALL_DIR}/tayori" config < "${TTY_DEV}"
            fi
        else
            echo -e "\033[1;36m==>\033[0m \033[1mInitial Telegram Configuration\033[0m"
            echo "  Tayori needs a Telegram Bot Token and Chat ID to send notifications."
            read -r -p "  Would you like to configure Tayori now? [Y/n] " DO_CONFIG < "${TTY_DEV}" || DO_CONFIG="y"
            if [[ -z "${DO_CONFIG}" || "${DO_CONFIG}" =~ ^[Yy]$ ]]; then
                "${INSTALL_DIR}/tayori" config < "${TTY_DEV}"
            else
                echo -e "  \033[1;33mℹ Skipping setup. Run 'tayori config' anytime to configure.\033[0m"
            fi
        fi
    fi
fi

echo -e "\n\033[1;32m✨ 便り (Tayori) installation complete!\033[0m"
echo -e "Run \033[1mtayori --help\033[0m to explore commands.\n"

