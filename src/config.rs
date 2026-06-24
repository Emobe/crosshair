use serde::{Deserialize, Deserializer, Serialize, Serializer, de};
use std::fmt;

// RGBA color, serializes as "#RRGGBBAA" hex.
// Deserializes from either "#RRGGBB", "#RRGGBBAA", or { r, g, b, a } table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color(pub [u8; 4]); // [r, g, b, a]

impl Color {
    pub fn r(self) -> u8 {
        self.0[0]
    }
    pub fn g(self) -> u8 {
        self.0[1]
    }
    pub fn b(self) -> u8 {
        self.0[2]
    }
    pub fn a(self) -> u8 {
        self.0[3]
    }

    // Premultiplied BGRA for UpdateLayeredWindow
    pub fn to_premul_bgra(self) -> [u8; 4] {
        let a = self.a() as u32;
        let r = (self.r() as u32 * a / 255) as u8;
        let g = (self.g() as u32 * a / 255) as u8;
        let b = (self.b() as u32 * a / 255) as u8;
        [b, g, r, self.a()]
    }
}

impl Serialize for Color {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&format!(
            "#{:02X}{:02X}{:02X}{:02X}",
            self.0[0], self.0[1], self.0[2], self.0[3]
        ))
    }
}

impl<'de> Deserialize<'de> for Color {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_any(ColorVisitor)
    }
}

struct ColorVisitor;

impl<'de> de::Visitor<'de> for ColorVisitor {
    type Value = Color;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "a hex color string \"#RRGGBB\" or \"#RRGGBBAA\", or a table with r, g, b, a fields"
        )
    }

    fn visit_str<E: de::Error>(self, v: &str) -> Result<Color, E> {
        let s = v.trim_start_matches('#');
        match s.len() {
            6 => {
                let r = u8::from_str_radix(&s[0..2], 16).map_err(E::custom)?;
                let g = u8::from_str_radix(&s[2..4], 16).map_err(E::custom)?;
                let b = u8::from_str_radix(&s[4..6], 16).map_err(E::custom)?;
                Ok(Color([r, g, b, 255]))
            }
            8 => {
                let r = u8::from_str_radix(&s[0..2], 16).map_err(E::custom)?;
                let g = u8::from_str_radix(&s[2..4], 16).map_err(E::custom)?;
                let b = u8::from_str_radix(&s[4..6], 16).map_err(E::custom)?;
                let a = u8::from_str_radix(&s[6..8], 16).map_err(E::custom)?;
                Ok(Color([r, g, b, a]))
            }
            _ => Err(E::custom("hex color must be #RRGGBB or #RRGGBBAA")),
        }
    }

    fn visit_map<A: de::MapAccess<'de>>(self, mut map: A) -> Result<Color, A::Error> {
        let mut r = None::<u8>;
        let mut g = None::<u8>;
        let mut b = None::<u8>;
        let mut a = None::<u8>;
        while let Some(key) = map.next_key::<String>()? {
            match key.as_str() {
                "r" => r = Some(map.next_value()?),
                "g" => g = Some(map.next_value()?),
                "b" => b = Some(map.next_value()?),
                "a" => a = Some(map.next_value()?),
                _ => {
                    let _: de::IgnoredAny = map.next_value()?;
                }
            }
        }
        Ok(Color([
            r.ok_or_else(|| de::Error::missing_field("r"))?,
            g.ok_or_else(|| de::Error::missing_field("g"))?,
            b.ok_or_else(|| de::Error::missing_field("b"))?,
            a.unwrap_or(255),
        ]))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Shape {
    Cross,
    Dot,
    Circle,
    T,
    X,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub color: Color,
    pub outline_color: Color,
    pub outline_thickness: u32,
    pub thickness: u32,
    pub size: u32,
    pub gap: u32,
    pub dot: bool,
    pub dot_radius: u32,
    pub shape: Shape,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            color: Color([0, 255, 0, 255]),
            outline_color: Color([0, 0, 0, 170]),
            outline_thickness: 1,
            thickness: 2,
            size: 10,
            gap: 4,
            dot: false,
            dot_radius: 2,
            shape: Shape::Cross,
        }
    }
}

impl Config {
    pub fn load() -> Self {
        let path = config_path();
        if path.exists() {
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            toml::from_str(&text).unwrap_or_default()
        } else {
            let cfg = Self::default();
            cfg.save();
            cfg
        }
    }

    pub fn save(&self) {
        let path = config_path();
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(text) = toml::to_string(self) {
            let _ = std::fs::write(path, text);
        }
    }
}

pub fn config_path() -> std::path::PathBuf {
    //let appdata = std::env::var("APPDATA").unwrap_or_default();
    //std::path::PathBuf::from(appdata).join("crosshair").join("config.toml")
    std::path::PathBuf::from("config.toml")
}
