use std::{
    collections::HashSet,
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
};

const DOCUMENT_LIMIT: usize = 32 * 1024;
const TURN_LIMIT: usize = 48 * 1024;
const GLOBAL_RULES: &[&str] = &[
    "Documents/GitHub/second-brain/scripts/global-CLAUDE.md",
    "second-brain/scripts/global-CLAUDE.md",
    ".codex/AGENTS.override.md",
    ".codex/AGENTS.md",
    ".config/opencode/AGENTS.md",
    ".claude/CLAUDE.md",
    ".pi/agent/AGENTS.md",
];
const PROJECT_RULES: &[&str] = &[
    "AGENTS.override.md",
    "AGENTS.md",
    "CLAUDE.md",
    ".claude/CLAUDE.md",
];

#[derive(Clone)]
pub(crate) struct LocalGuidance {
    home: Option<PathBuf>,
}

struct Document {
    path: PathBuf,
    resolved: PathBuf,
    text: String,
}

pub(crate) struct Skill(Document);

impl LocalGuidance {
    pub(crate) fn discover() -> Self {
        Self::new(directories::BaseDirs::new().map(|dirs| dirs.home_dir().to_path_buf()))
    }

    pub(crate) fn new(home: Option<PathBuf>) -> Self {
        Self {
            home: home.and_then(|path| path.canonicalize().ok()),
        }
    }

    pub(crate) fn available_skills(&self) -> Vec<String> {
        let Some(root) = self.skills_directory() else {
            return Vec::new();
        };
        let Ok(entries) = fs::read_dir(&root) else {
            return Vec::new();
        };
        let mut names = entries
            .flatten()
            .filter_map(|entry| entry.file_name().into_string().ok())
            .filter(|name| self.skill(name).is_some())
            .collect::<Vec<_>>();
        names.sort_unstable();
        names
    }

    pub(crate) fn skill(&self, name: &str) -> Option<Skill> {
        let (path, resolved) = skill_path(&self.skills_directory()?, name)?;
        read_document(path, resolved).map(Skill)
    }

    pub(crate) fn for_turn(&self, workspace: &Path, skill: Option<Skill>) -> String {
        let mut sections = Vec::new();
        let mut seen = HashSet::new();
        let mut remaining = TURN_LIMIT;
        if let Some(Skill(document)) = skill {
            push_document(
                &mut sections,
                &mut seen,
                &mut remaining,
                "Selected Agent Skill",
                document,
            );
        }

        if let Ok(workspace) = workspace.canonicalize() {
            let root = workspace
                .ancestors()
                .find(|path| path.join(".git").exists())
                .unwrap_or(&workspace);
            for directory in workspace
                .ancestors()
                .take_while(|path| path.starts_with(root))
            {
                if let Some(document) = find_rule(directory, root, PROJECT_RULES) {
                    push_document(
                        &mut sections,
                        &mut seen,
                        &mut remaining,
                        "Workspace rules",
                        document,
                    );
                }
            }
        }
        if let Some(home) = &self.home
            && let Some(document) = find_rule(home, home, GLOBAL_RULES)
        {
            push_document(
                &mut sections,
                &mut seen,
                &mut remaining,
                "Shared global rules",
                document,
            );
        }

        sections.reverse();
        sections.join("\n\n")
    }

    fn skills_directory(&self) -> Option<PathBuf> {
        Some(self.home.as_ref()?.join(".agents").join("skills"))
    }
}

fn skill_path(root: &Path, name: &str) -> Option<(PathBuf, PathBuf)> {
    if name.is_empty()
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
    {
        return None;
    }
    let directory = root.join(name);
    let path = directory.join("SKILL.md");
    // Universal installers can link the skill directory to its checkout.
    let resolved = bounded_file(&path, &directory.canonicalize().ok()?)?;
    Some((path, resolved))
}

fn find_rule(directory: &Path, boundary: &Path, names: &[&str]) -> Option<Document> {
    names.iter().find_map(|name| {
        let path = directory.join(name);
        let resolved = bounded_file(&path, boundary)?;
        read_document(path, resolved)
    })
}

fn bounded_file(path: &Path, boundary: &Path) -> Option<PathBuf> {
    let resolved = path.canonicalize().ok()?;
    if !resolved.starts_with(boundary) {
        return None;
    }
    let metadata = resolved.metadata().ok()?;
    (metadata.is_file() && metadata.len() > 0 && metadata.len() <= DOCUMENT_LIMIT as u64)
        .then_some(resolved)
}

fn read_document(path: PathBuf, resolved: PathBuf) -> Option<Document> {
    let mut text = String::new();
    File::open(&resolved)
        .ok()?
        .take((DOCUMENT_LIMIT + 1) as u64)
        .read_to_string(&mut text)
        .ok()?;
    if text.len() > DOCUMENT_LIMIT || text.trim().is_empty() {
        return None;
    }
    Some(Document {
        path,
        resolved,
        text,
    })
}

fn push_document(
    sections: &mut Vec<String>,
    seen: &mut HashSet<PathBuf>,
    remaining: &mut usize,
    label: &str,
    document: Document,
) {
    let section = format!("{label} ({})\n\n{}", document.path.display(), document.text);
    let bytes = section.len() + 2;
    if bytes <= *remaining && seen.insert(document.resolved) {
        sections.push(section);
        *remaining -= bytes;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixture(PathBuf);

    impl Fixture {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!("kumo-guidance-{}", uuid::Uuid::new_v4()));
            fs::create_dir(&path).unwrap();
            Self(path)
        }

        fn write(&self, relative: &str, text: &str) {
            let path = self.0.join(relative);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }

    #[test]
    fn loads_shared_then_repo_rules_with_the_nearest_override_last() {
        let fixture = Fixture::new();
        fixture.write(
            "second-brain/scripts/global-CLAUDE.md",
            "shared global rules",
        );
        fixture.write(".codex/AGENTS.md", "global fallback");
        fixture.write("AGENTS.md", "rules above the repository");
        fixture.write("repo/.git", "gitdir: linked-worktree");
        fixture.write("repo/CLAUDE.md", "repo Claude rules");
        fixture.write("repo/nested/AGENTS.md", "nested default");
        fixture.write("repo/nested/AGENTS.override.md", "nested override");
        let local = LocalGuidance::new(Some(fixture.0.clone()));

        let context = local.for_turn(&fixture.0.join("repo/nested"), None);
        let global = context.find("shared global rules").unwrap();
        let repo = context.find("repo Claude rules").unwrap();
        let nested = context.find("nested override").unwrap();
        assert!(global < repo && repo < nested);
        assert!(!context.contains("global fallback"));
        assert!(!context.contains("rules above the repository"));
        assert!(!context.contains("nested default"));
    }

    #[test]
    fn falls_back_to_installed_rules_and_discovers_the_next_turn_from_disk() {
        let fixture = Fixture::new();
        fixture.write(".config/opencode/AGENTS.md", "OpenCode global rules");
        fixture.write("workspace/.claude/CLAUDE.md", "Claude project rules");
        let local = LocalGuidance::new(Some(fixture.0.clone()));
        let workspace = fixture.0.join("workspace");
        let first = local.for_turn(&workspace, None);
        assert!(first.contains("OpenCode global rules"));
        assert!(first.contains("Claude project rules"));

        fixture.write("workspace/AGENTS.md", "Portable project rules");
        let next = local.for_turn(&workspace, None);
        assert!(next.contains("Portable project rules"));
        assert!(!next.contains("Claude project rules"));
    }

    #[test]
    fn looks_up_only_usable_skills_by_name() {
        let fixture = Fixture::new();
        fixture.write(".agents/skills/beta/SKILL.md", "beta skill");
        fixture.write(".agents/skills/alpha/SKILL.md", "alpha skill");
        fixture.write(".agents/skills/empty/SKILL.md", "  ");
        fixture.write(
            ".agents/skills/big/SKILL.md",
            &"x".repeat(DOCUMENT_LIMIT + 1),
        );
        fixture.write(".agents/skills/no-body/README.md", "# No skill");
        fixture.write(".agents/outside/SKILL.md", "outside the skills directory");
        let local = LocalGuidance::new(Some(fixture.0.clone()));
        assert_eq!(local.available_skills(), ["alpha", "beta"]);
        for name in ["../outside", r"..\outside", "missing", "big", "empty"] {
            assert!(local.skill(name).is_none(), "{name}");
        }
        let skill = local.skill("alpha").unwrap();
        let context = local.for_turn(&fixture.0, Some(skill));
        assert!(context.contains("alpha skill"));
        assert!(!context.contains("beta skill"));
    }

    #[test]
    fn selected_skill_and_nearest_rules_fit_before_broader_rules() {
        let fixture = Fixture::new();
        fixture.write("repo/.git", "gitdir: linked-worktree");
        fixture.write("repo/AGENTS.md", &"parent rule\n".repeat(2700));
        fixture.write("repo/nested/AGENTS.md", &"closest rule\n".repeat(1250));
        fixture.write(
            ".agents/skills/chosen/SKILL.md",
            &"selected skill\n".repeat(2050),
        );
        let local = LocalGuidance::new(Some(fixture.0.clone()));
        let context = local.for_turn(&fixture.0.join("repo/nested"), local.skill("chosen"));
        assert!(context.len() <= TURN_LIMIT);
        assert!(context.contains("closest rule"));
        assert!(context.contains("selected skill"));
        assert!(!context.contains("parent rule"));
    }

    #[cfg(unix)]
    #[test]
    fn accepts_installer_symlinks_without_following_an_escaping_skill_file() {
        use std::os::unix::fs::symlink;

        let fixture = Fixture::new();
        fixture.write("checkout/linked/SKILL.md", "installed skill");
        fixture.write("checkout/broken/README.md", "directory entry");
        fixture.write("outside/SKILL.md", "unrelated file");
        fs::create_dir_all(fixture.0.join(".agents/skills")).unwrap();
        symlink(
            "../../checkout/linked",
            fixture.0.join(".agents/skills/linked"),
        )
        .unwrap();
        symlink(
            "../../checkout/broken",
            fixture.0.join(".agents/skills/broken"),
        )
        .unwrap();
        symlink(
            "../../outside/SKILL.md",
            fixture.0.join("checkout/broken/SKILL.md"),
        )
        .unwrap();
        let local = LocalGuidance::new(Some(fixture.0.clone()));
        assert_eq!(local.available_skills(), ["linked"]);
        assert!(local.skill("linked").is_some());
        assert!(local.skill("broken").is_none());
    }
}
