use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

use crate::catalog;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub resource: String,
    pub blips: Vec<Blip>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Blip {
    pub label: String,
    pub coords: [f32; 3],
    pub sprite: Sprite,
    #[serde(default)]
    pub color: u8,
    #[serde(default = "default_scale")]
    pub scale: f32,
    #[serde(default)]
    pub short_range: bool,
}

#[derive(Deserialize, Serialize)]
#[serde(untagged)]
pub enum Sprite {
    Id(u16),
    Name(String),
}

impl Config {
    pub fn read(path: &Path) -> Result<Self> {
        let text = fs::read_to_string(path)
            .with_context(|| format!("could not read {}", path.display()))?;
        toml::from_str(text.strip_prefix('\u{feff}').unwrap_or(&text))
            .with_context(|| format!("invalid config in {}", path.display()))
    }

    pub fn render_client(&self) -> Result<String> {
        ensure!(
            !self.resource.is_empty()
                && self
                    .resource
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_')),
            "resource must use only letters, digits, hyphens, and underscores"
        );
        ensure!(
            !matches!(
                self.resource.to_ascii_uppercase().as_bytes(),
                b"CON"
                    | b"PRN"
                    | b"AUX"
                    | b"NUL"
                    | [b'C', b'O', b'M', b'0'..=b'9']
                    | [b'L', b'P', b'T', b'0'..=b'9']
            ),
            "resource name is reserved on Windows"
        );
        ensure!(!self.blips.is_empty(), "add at least one blip");

        let mut lua = String::from("local blips = {\n");
        for (index, blip) in self.blips.iter().enumerate() {
            blip.write_lua(&mut lua)
                .with_context(|| format!("blip {} ({:?})", index + 1, blip.label))?;
        }
        lua.push_str("}\n\n");
        lua.push_str(include_str!("client.lua"));
        Ok(lua)
    }

    pub fn export(&self, parent: &Path) -> Result<PathBuf> {
        let client = self.render_client()?;
        let path = parent.join(&self.resource);
        fs::create_dir(&path).with_context(|| format!("could not create {}", path.display()))?;
        let files = [
            ("client.lua", client.as_str()),
            ("fxmanifest.lua", include_str!("fxmanifest.lua")),
        ];
        for (index, (name, contents)) in files.iter().enumerate() {
            let file = path.join(name);
            if let Err(error) = fs::write(&file, contents) {
                for (name, _) in &files[..=index] {
                    let _ = fs::remove_file(path.join(name));
                }
                let _ = fs::remove_dir(&path);
                return Err(error).with_context(|| format!("could not write {}", file.display()));
            }
        }
        Ok(path)
    }
}

impl Blip {
    pub fn new(label: String, coords: [f32; 3]) -> Self {
        Self {
            label,
            coords,
            sprite: Sprite::Id(1),
            color: 0,
            scale: default_scale(),
            short_range: false,
        }
    }

    pub fn validate(&self) -> Result<u16> {
        ensure!(
            !self.label.trim().is_empty() && !self.label.chars().any(char::is_control),
            "label must contain text and use no control characters"
        );
        ensure!(
            self.coords.iter().all(|coord| coord.is_finite()),
            "coordinates must be finite"
        );
        ensure!(self.color <= 85, "color must be between 0 and 85");
        ensure!(
            self.scale.is_finite() && self.scale > 0.0,
            "scale must be finite and greater than zero"
        );

        self.sprite.resolve()
    }

    pub fn quoted_label(&self) -> String {
        format!(
            "\"{}\"",
            self.label.replace('\\', "\\\\").replace('"', "\\\"")
        )
    }

    fn write_lua(&self, lua: &mut String) -> Result<()> {
        let sprite = self.validate()?;
        let [x, y, z] = self.coords;
        let label = self.quoted_label();
        writeln!(
            lua,
            "    {{ x = {x:?}, y = {y:?}, z = {z:?}, sprite = {sprite}, color = {}, scale = {:?}, shortRange = {}, label = {label} }},",
            self.color, self.scale, self.short_range
        )?;
        Ok(())
    }
}

impl Sprite {
    pub fn resolve(&self) -> Result<u16> {
        match self {
            Self::Id(id) => {
                ensure!(
                    catalog::sprites().any(|sprite| sprite.id == *id),
                    "unknown sprite ID {id}"
                );
                Ok(*id)
            }
            Self::Name(name) => {
                let normalized = catalog::normalize(name);
                let mut matches = catalog::sprites().filter(|sprite| {
                    sprite.name == normalized
                        || sprite.name.strip_prefix("radar_") == Some(normalized.as_str())
                });
                let sprite = matches
                    .next()
                    .with_context(|| format!("unknown sprite {name:?}"))?;
                ensure!(
                    matches.next().is_none(),
                    "sprite {name:?} is ambiguous, use its numeric ID"
                );
                Ok(sprite.id)
            }
        }
    }
}

fn default_scale() -> f32 {
    0.8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_sprites_and_escapes_labels_in_lua() {
        let config: Config = toml::from_str(
            r#"
resource = "my_blips"

[[blips]]
label = 'José "Garage" \ East'
coords = [1, -2.5, 3]
sprite = "Garage"
"#,
        )
        .unwrap();
        let client = config.render_client().unwrap();
        assert!(client.contains("x = 1.0, y = -2.5, z = 3.0, sprite = 357"));
        assert!(client.contains(r#"label = "José \"Garage\" \\ East""#));
        assert!(Sprite::Name("mp_crew".into()).resolve().is_err());
    }
}
