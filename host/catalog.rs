use super::*;
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Catalog {
    pub agents: BTreeMap<String, String>,
    pub skills: BTreeMap<String, String>,
}

impl Catalog {
    pub fn load(dir: &Path) -> Res<Self> {
        let mut out = Self::default();
        for (folder, map) in [("agents", &mut out.agents), ("skills", &mut out.skills)] {
            let path = dir.join(folder);
            if !path.exists() {
                continue;
            }
            for entry in fs::read_dir(path)? {
                let mut p = entry?.path();
                if p.is_dir() {
                    p = p.join("SKILL.md")
                }
                if p.extension().and_then(|x| x.to_str()) != Some("md") {
                    continue;
                }
                let text = fs::read_to_string(&p)?.replace("\r\n", "\n");
                let (header, body) = text
                    .strip_prefix("---\n")
                    .and_then(|x| x.split_once("\n---\n"))
                    .ok_or_else(|| format!("invalid header in {}", p.display()))?;
                let field = |key: &str| {
                    header
                        .lines()
                        .find_map(|line| line.strip_prefix(key))
                        .map(str::trim)
                };
                let name = field("name:").ok_or("missing name")?;
                if name.is_empty() || name == "lead" || name.contains(char::is_whitespace) {
                    return Err("invalid spec name".into());
                }
                let value = if folder == "agents" {
                    let tools = field("tools:")
                        .unwrap_or("[*]")
                        .trim_matches(['[', ']'])
                        .replace(' ', "");
                    format!(
                        "{} {} {}",
                        field("steps:").unwrap_or("12"),
                        if tools.is_empty() { "-" } else { &tools },
                        body.trim()
                    )
                } else {
                    body.trim().to_string()
                };
                map.insert(name.into(), value);
            }
        }
        Ok(out)
    }
    pub fn names(&self) -> String {
        self.agents.keys().cloned().collect::<Vec<_>>().join(" ")
    }
    pub fn describe(&self) -> String {
        format!(
            "Agents: {}\nSkills: {}",
            self.names(),
            self.skills.keys().cloned().collect::<Vec<_>>().join(" ")
        )
    }
}
