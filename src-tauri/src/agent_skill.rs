use crate::types::AgentSkillTarget;
use anyhow::{anyhow, Result};
use std::fs;
use std::path::{Path, PathBuf};

struct KnownAgent {
    id: &'static str,
    name: &'static str,
    /// Relative to user home directory: (parent_dir_that_proves_agent_exists, skills_subdir)
    parent_rel: &'static [&'static str],
    skills_rel: &'static [&'static str],
}

const KNOWN_AGENTS: &[KnownAgent] = &[
    KnownAgent {
        id: "antigravity",
        name: "Google Antigravity",
        parent_rel: &[".gemini", "antigravity"],
        skills_rel: &[".gemini", "antigravity", "skills"],
    },
    KnownAgent {
        id: "claude",
        name: "Claude Code",
        parent_rel: &[".claude"],
        skills_rel: &[".claude", "skills"],
    },
    KnownAgent {
        id: "codex",
        name: "OpenAI Codex",
        parent_rel: &[".codex"],
        skills_rel: &[".codex", "skills"],
    },
    KnownAgent {
        id: "cursor",
        name: "Cursor",
        parent_rel: &[".cursor"],
        skills_rel: &[".cursor", "skills"],
    },
    KnownAgent {
        id: "generic",
        name: "Generic AI Agents (~/.agents)",
        parent_rel: &[".agents"],
        skills_rel: &[".agents", "skills"],
    },
];

fn join_segments(base: &Path, segs: &[&str]) -> PathBuf {
    let mut p = base.to_path_buf();
    for s in segs {
        p.push(s);
    }
    p
}

/// Discovers ONLY agent skill directories whose parent tool directory already exists on this machine.
pub fn detect_agent_targets() -> Vec<AgentSkillTarget> {
    let Some(home) = dirs::home_dir() else {
        return vec![];
    };

    let mut targets = Vec::new();
    for agent in KNOWN_AGENTS {
        let parent_dir = join_segments(&home, agent.parent_rel);
        let skills_dir = join_segments(&home, agent.skills_rel);
        if parent_dir.is_dir() || skills_dir.is_dir() {
            let skill_path = skills_dir.join("reforma").join("SKILL.md");
            targets.push(AgentSkillTarget {
                id: agent.id.to_string(),
                name: agent.name.to_string(),
                skills_dir: skills_dir.display().to_string(),
                installed: skill_path.is_file(),
                skill_path: skill_path.display().to_string(),
            });
        }
    }
    targets
}

pub fn generate_skill_markdown(exe_path: &Path) -> String {
    let exe = exe_path.display();
    format!(
        r#"---
name: reforma
description: Use Reforma's 100% local offline CLI to inspect supported conversions and convert images, SVGs, PDFs, documents, ebooks (EPUB), subtitles (SRT/VTT/ASS), archives (ZIP/CBZ), and spreadsheets/data (CSV/JSON/YAML/TOML/XLSX) without uploading files.
---

# Reforma Offline File Converter

Reforma is installed locally at:
`{exe}`

Use Reforma whenever the user asks to convert file formats locally, combine images into a PDF, extract PDF pages or text, shrink images under a target file size, convert subtitles or EPUB ebooks, or transform structured data (`CSV/XLSX/JSON/YAML/TOML`).

## Commands (Always Prefer `--json`)

1. **Check available engines and capabilities:**
   ```bash
   "{exe}" capabilities --json
   ```

2. **List valid target formats for a specific file:**
   ```bash
   "{exe}" targets "<file>" --json
   ```

3. **Convert one or more files:**
   ```bash
   "{exe}" convert "<file1>" "<file2>" --to webp --output-dir "<dir>" --json
   ```

4. **Combine multiple images or PDFs into one PDF:**
   ```bash
   "{exe}" convert img1.png img2.png --to pdf --merge --json
   ```

5. **Shrink an image to fit under a size limit (in KB):**
   ```bash
   "{exe}" convert large.png --to jpg --target-size-kb 8000 --json
   ```

## Guidelines
- Always inspect `results[].warnings` alongside `results[].outputPaths` and surface any fidelity warnings to the user.
- Do not overwrite existing files unless the user explicitly asks (`--overwrite`).
- All conversions run 100% offline with zero network uploads.
"#
    )
}

pub fn install_skill_for_target(target_id: &str, exe_path: &Path) -> Result<Vec<AgentSkillTarget>> {
    let targets = detect_agent_targets();
    let target = targets
        .into_iter()
        .find(|t| t.id == target_id)
        .ok_or_else(|| anyhow!("Agent skill directory '{}' was not detected on this system.", target_id))?;

    let skill_file = PathBuf::from(&target.skill_path);
    if let Some(parent) = skill_file.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&skill_file, generate_skill_markdown(exe_path))?;
    Ok(detect_agent_targets())
}

pub fn uninstall_skill_for_target(target_id: &str) -> Result<Vec<AgentSkillTarget>> {
    let targets = detect_agent_targets();
    if let Some(target) = targets.into_iter().find(|t| t.id == target_id) {
        let skill_file = PathBuf::from(&target.skill_path);
        if let Some(dir) = skill_file.parent() {
            if dir.exists() && dir.file_name().and_then(|n| n.to_str()) == Some("reforma") {
                let _ = fs::remove_dir_all(dir);
            }
        }
    }
    Ok(detect_agent_targets())
}
