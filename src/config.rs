use std::fmt::Write;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use crate::catalog;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub resource: String,
    pub blips: Vec<Blip>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Blip {
    label: String,
    coords: [f32; 3],
    sprite: Sprite,
    #[serde(default)]
    color: u8,
    #[serde(default = "default_scale")]
    scale: f32,
    #[serde(default)]
    short_range: bool,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Sprite {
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
}

impl Blip {
    fn write_lua(&self, lua: &mut String) -> Result<()> {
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

        let sprite = self.sprite.resolve()?;
        let [x, y, z] = self.coords;
        let label = self.label.replace('\\', "\\\\").replace('"', "\\\"");
        writeln!(
            lua,
            "    {{ x = {x:?}, y = {y:?}, z = {z:?}, sprite = {sprite}, color = {}, scale = {:?}, shortRange = {}, label = \"{label}\" }},",
            self.color, self.scale, self.short_range
        )?;
        Ok(())
    }
}

impl Sprite {
    fn resolve(&self) -> Result<u16> {
        match self {
            Self::Id(id) => {
                ensure!(
                    catalog::sprites().any(|(sprite, _)| sprite == *id),
                    "unknown sprite ID {id}"
                );
                Ok(*id)
            }
            Self::Name(name) => {
                let normalized = catalog::normalize(name);
                let mut matches = catalog::sprites().filter(|(_, sprite)| {
                    *sprite == normalized
                        || sprite.strip_prefix("radar_") == Some(normalized.as_str())
                });
                let (id, _) = matches
                    .next()
                    .with_context(|| format!("unknown sprite {name:?}"))?;
                ensure!(
                    matches.next().is_none(),
                    "sprite {name:?} is ambiguous, use its numeric ID"
                );
                Ok(id)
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
