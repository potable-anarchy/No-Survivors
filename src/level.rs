//! Load Fusion's Unicode text arrays and the browser editor's JSON exports.
use glam::Vec2;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub struct Level {
    pub name: String,
    pub layers: Layers,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layers {
    pub floors: Vec<Object>,
    pub items: Vec<Object>,
    pub walls: Vec<Object>,
    pub furniture: Vec<Object>,
    pub player: Vec<Object>,
    pub enemies: Vec<Object>,
    pub messages: Vec<Object>,
    pub teleporters: Vec<Object>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Object {
    pub pos: Vec2,
    pub kind: String,
    /// Fusion degrees, increasing counterclockwise.
    pub rotation: f32,
    pub text: String,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Export {
    name: String,
    tile_size: i32,
    bounds: Bounds,
    layers: BTreeMap<String, Vec<Placement>>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Bounds {
    min_x: i32,
    min_y: i32,
    max_x: i32,
    max_y: i32,
}

#[derive(Deserialize, Serialize)]
struct Placement {
    #[serde(rename = "type")]
    kind: String,
    x: i32,
    y: i32,
    #[serde(default)]
    rotation: f32,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    text: String,
}

impl Layers {
    fn place(&mut self, p: Placement, layer: Option<&str>) -> Result<(), String> {
        if crate::art::tile(&p.kind) == 0 {
            return Err(format!("Unsupported tile {}", p.kind));
        }
        // Keep pixel coordinates exactly representable, including sub-tile movement.
        if !p.rotation.is_finite()
            || [p.x, p.y]
                .iter()
                .any(|v| v % 16 != 0 || v.unsigned_abs() > 1 << 20)
        {
            return Err(format!(
                "Invalid placement of {} at {}, {}",
                p.kind, p.x, p.y
            ));
        }
        let (name, target) = match p.kind.as_str() {
            "Tile_Player_Start" => ("player", &mut self.player),
            "Tile_Enemy" => ("enemies", &mut self.enemies),
            "Tile_Teleporter" => ("teleporters", &mut self.teleporters),
            "Tile_Message" => ("messages", &mut self.messages),
            "Tile_Window" | "Tile_Wall" | "Tile_Destructible Wall" | "Tile_Invisible Wall" => {
                ("walls", &mut self.walls)
            }
            s if s.starts_with("Tile_Door") => ("walls", &mut self.walls),
            s if s.starts_with("Tile_Item_") => ("items", &mut self.items),
            s if s.starts_with("Tile_Floor_") => ("floors", &mut self.floors),
            s if s.starts_with("Tile_") => ("furniture", &mut self.furniture),
            _ => return Err(format!("Invalid object type {:?}", p.kind)),
        };
        if layer.is_some_and(|l| l != name) {
            return Err(format!("{} belongs in {name}", p.kind));
        }
        target.push(Object {
            pos: Vec2::new(p.x as f32, p.y as f32),
            kind: p.kind,
            rotation: p.rotation,
            text: p.text.trim().to_owned(),
        });
        Ok(())
    }

    fn finish(self, name: String) -> Result<Level, String> {
        if self.player.len() != 1 {
            return Err("A level needs exactly one player start".into());
        }
        Ok(Level { name, layers: self })
    }
}

fn word(data: &mut &[u8]) -> Result<usize, String> {
    let (bytes, rest) = data.split_first_chunk().ok_or("Truncated array")?;
    *data = rest;
    Ok(u32::from_le_bytes(*bytes) as usize)
}

fn cell(data: &mut &[u8]) -> Result<String, String> {
    let n = word(data)?.checked_mul(2).ok_or("Invalid cell length")?;
    if n == 0 {
        return Ok(String::new());
    }
    let (bytes, rest) = data.split_at_checked(n).ok_or("Truncated cell")?;
    *data = rest;
    let (pairs, _) = bytes.as_chunks::<2>();
    let units = pairs.iter().copied().map(u16::from_le_bytes);
    char::decode_utf16(units)
        .collect::<Result<_, _>>()
        .map_err(|e| e.to_string())
}

impl Level {
    pub fn from_arr(name: &str, bytes: &[u8]) -> Result<Self, String> {
        let mut data = bytes
            .strip_prefix(b"MFU ARRAY\0\x02\0\0\0")
            .ok_or("Expected a Fusion v2 array")?;
        let (width, rows, depth, flags) = (
            word(&mut data)?,
            word(&mut data)?,
            word(&mut data)?,
            word(&mut data)?,
        );
        if flags & 2 == 0 || width < depth.max(5) || rows == 0 || depth < 2 {
            return Err("Invalid text array header".into());
        }
        // Every cell has a u32 length, even in the many unused rows.
        if width > data.len() / 4 / depth / rows {
            return Err("Truncated array for declared dimensions".into());
        }
        // Plane zero holds object counts indexed by plane. X varies fastest.
        let mut counts = Vec::new();
        for i in 0..width * rows {
            let value = cell(&mut data)?;
            if (1..depth).contains(&i) {
                counts.push(if value.is_empty() {
                    0
                } else {
                    value.parse::<usize>().map_err(|_| "Invalid object count")?
                });
            }
        }
        let mut layers = Layers::default();
        for (plane, expected) in counts.into_iter().enumerate() {
            let mut placed = 0;
            for _ in 0..rows {
                let kind = cell(&mut data)?;
                if kind.is_empty() {
                    // Empty rows consist entirely of zero-length cells.
                    let (row, rest) = data
                        .split_at_checked(4 * (width - 1))
                        .ok_or("Truncated row")?;
                    if row.iter().any(|&v| v != 0) {
                        return Err("Unnamed object in level".into());
                    }
                    data = rest;
                    continue;
                }
                let x = cell(&mut data)?
                    .parse()
                    .map_err(|_| "Invalid x coordinate")?;
                let y = cell(&mut data)?
                    .parse()
                    .map_err(|_| "Invalid y coordinate")?;
                let angle = cell(&mut data)?;
                let rotation = if angle.is_empty() {
                    0.0
                } else {
                    angle.parse().map_err(|_| "Invalid rotation")?
                };
                let text = cell(&mut data)?;
                for _ in 5..width {
                    cell(&mut data)?;
                }
                layers.place(
                    Placement {
                        kind,
                        x,
                        y,
                        rotation,
                        text,
                    },
                    None,
                )?;
                placed += 1;
            }
            if placed != expected {
                return Err(format!(
                    "Plane {} declared {expected} objects, found {placed}",
                    plane + 1
                ));
            }
        }
        if !data.is_empty() {
            return Err("Trailing bytes after array".into());
        }
        layers.finish(name.into())
    }

    /// Export all eight editor layers with bounds measured at tile centers.
    pub fn to_json(&self) -> Vec<u8> {
        let l = &self.layers;
        let mut layers = BTreeMap::new();
        let mut min = l.player[0].pos.as_ivec2();
        let mut max = min;
        for (key, objects) in [
            ("floors", &l.floors),
            ("items", &l.items),
            ("walls", &l.walls),
            ("furniture", &l.furniture),
            ("player", &l.player),
            ("enemies", &l.enemies),
            ("messages", &l.messages),
            ("teleporters", &l.teleporters),
        ] {
            let placements = objects
                .iter()
                .map(|o| {
                    let pos = o.pos.as_ivec2();
                    min = min.min(pos);
                    max = max.max(pos);
                    Placement {
                        x: pos.x,
                        y: pos.y,
                        kind: o.kind.clone(),
                        rotation: o.rotation,
                        text: o.text.clone(),
                    }
                })
                .collect();
            layers.insert(key.to_owned(), placements);
        }
        serde_json::to_vec(&Export {
            name: self.name.clone(),
            tile_size: 16,
            bounds: Bounds {
                min_x: min.x,
                min_y: min.y,
                max_x: max.x,
                max_y: max.y,
            },
            layers,
        })
        .expect("editor export contains only JSON-compatible types")
    }

    pub fn from_json(bytes: &[u8]) -> Result<Self, String> {
        let mut file: Export = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        let b = file.bounds;
        if file.tile_size != 16 || b.min_x > b.max_x || b.min_y > b.max_y {
            return Err("Invalid level bounds or tile size".into());
        }
        let mut layers = Layers::default();
        for key in [
            "floors",
            "items",
            "walls",
            "furniture",
            "player",
            "enemies",
            "messages",
            "teleporters",
        ] {
            let objects = file
                .layers
                .remove(key)
                .ok_or_else(|| format!("Missing layer {key}"))?;
            for p in objects {
                layers.place(p, Some(key))?;
            }
        }
        layers.finish(file.name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn six_fusion_maps_match_editor_exports_object_for_object() {
        for (name, enemies) in [
            ("Tutorial Level", 18),
            ("alley", 65),
            ("hotel", 6),
            ("maze2", 53),
            ("diner", 41),
            ("Big run", 0),
        ] {
            let arr = fs::read(format!("levels/{name}.arr")).unwrap();
            let json = fs::read(format!("browser/public/assets/levels/{name}.json")).unwrap();
            let original = Level::from_arr(name, &arr).unwrap();
            assert_eq!(original.layers.enemies.len(), enemies, "{name}");
            assert_eq!(original, Level::from_json(&json).unwrap(), "{name}");
        }
    }

    #[test]
    fn editor_roundtrip_preserves_layers_and_recomputes_center_bounds() {
        for &(key, _, _) in crate::MISSIONS {
            let path = format!("browser/public/assets/levels/{key}.json");
            let bytes = fs::read(path).unwrap();
            let original = Level::from_json(&bytes).unwrap();
            let exported = original.to_json();
            assert_eq!(Level::from_json(&exported).unwrap(), original, "{key}");
            let bounds = |data: &[u8]| {
                serde_json::from_slice::<serde_json::Value>(data).unwrap()["bounds"].take()
            };
            assert_eq!(bounds(&exported), bounds(&bytes), "{key}");
        }
    }

    #[test]
    fn corrupt_arrays_return_errors() {
        let mut data = fs::read("levels/Big run.arr").unwrap();
        for length in [0, 12, 29, data.len() - 1] {
            assert!(Level::from_arr("test", &data[..length]).is_err());
        }
        data[38] = b'9'; // corrupt the declared floor count
        assert!(Level::from_arr("test", &data).is_err());
        data[14..26].fill(255);
        assert!(Level::from_arr("test", &data).is_err());
    }

    #[test]
    fn cell_lengths_count_utf16_units() {
        let mut data = &[2, 0, 0, 0, 0x3c, 0xd8, 0xae, 0xdf][..];
        assert_eq!(cell(&mut data).unwrap(), "\u{1f3ae}");
        assert!(data.is_empty());
        let mut truncated_pair = &[1, 0, 0, 0, 0x3c, 0xd8][..];
        assert!(cell(&mut truncated_pair).is_err());
    }

    #[test]
    fn invalid_exports_return_errors() {
        let json = fs::read("browser/public/assets/levels/Big run.json").unwrap();
        let mut doc: serde_json::Value = serde_json::from_slice(&json).unwrap();
        let invalid =
            |doc: &serde_json::Value| Level::from_json(&serde_json::to_vec(doc).unwrap()).is_err();
        doc["tileSize"] = 32.into();
        assert!(invalid(&doc));
        doc["tileSize"] = 16.into();
        doc["layers"]["player"][0]["x"] = 1.into();
        assert!(invalid(&doc));
        doc["layers"]["player"] = serde_json::json!([]);
        assert!(invalid(&doc));
    }
}
