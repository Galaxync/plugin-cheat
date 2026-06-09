use std::{
    env,
    fs,
    ops::Deref,
    path::Path,
};

use anyhow::{
    bail,
    Context,
};
use serde_json::{
    Map,
    Value,
};
use utils_state::{
    State,
    StateCacheType,
    StateRegistry,
};

pub const OFFSETS_ENV_VAR: &str = "VT_PUBG_OFFSETS_PATH";
pub const DEFAULT_TARGET_VERSION: &str = "37.2.1.85";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PubgOffsets {
    pub target_version: Option<String>,

    pub decrypt_offset: u64,
    pub entry_offset: u64,
    pub g_names_offset: u64,
    pub elements_per_chunk: u64,

    pub game_instance: u64,
    pub local_players: u64,
    pub actors: u64,
    pub component_location: u64,
    pub current_level: u64,
    pub player_controller: u64,
    pub player_camera_manager: u64,
    pub camera_pos: u64,
    pub camera_rot: u64,
    pub root_component: u64,
    pub mesh: u64,
    pub actor_id: u64,
    pub last_team_num: u64,
    pub always_create_physics_state: u64,

    pub health: u64,
    pub health0: u64,
    pub health1: u64,
    pub health2: u64,
    pub health3: u64,
    pub health4: u64,
    pub health5: u64,
    pub health6: u64,
    pub health_xor_keys: [u32; 16],
}

impl Default for PubgOffsets {
    fn default() -> Self {
        Self {
            target_version: Some(DEFAULT_TARGET_VERSION.to_string()),

            decrypt_offset: 0x0F2F5F28,
            entry_offset: 0x10910A98,
            g_names_offset: 0x10B56A90,
            elements_per_chunk: 0x41BC,

            game_instance: 0x0868,
            local_players: 0x00F0,
            actors: 0x01E0,
            component_location: 0x02F0,
            current_level: 0x0110,
            player_controller: 0x0030,
            player_camera_manager: 0x04C0,
            camera_pos: 0x1014,
            camera_rot: 0x15A0,
            root_component: 0x0028,
            mesh: 0x0480,
            actor_id: 0x0010,
            last_team_num: 0x1CA0,
            always_create_physics_state: 0x0488,

            health: 0x0980,
            health0: 0x0350,
            health1: 0x0970,
            health2: 0x0A40,
            health3: 0x0994,
            health4: 0x0980,
            health5: 0x0995,
            health6: 0x0990,
            health_xor_keys: [
                0xCEC7A59A, 0x9B63B2F1, 0xCAF395BD, 0xF138486B, 0xEC911D0A, 0x23DDA8D3, 0x09456BC8,
                0xBD39B321, 0x0BA87A58, 0xA8EFF187, 0xE275E4B3, 0x9F8ADBF0, 0xBDEC34D5, 0xF1936B07,
                0x6B099E38, 0xE7D22A2B,
            ],
        }
    }
}

impl PubgOffsets {
    pub fn load_from_env() -> anyhow::Result<Self> {
        let Some(path) = env::var_os(OFFSETS_ENV_VAR).filter(|value| !value.is_empty()) else {
            return Ok(Self::default());
        };

        Self::load_from_path(path)
    }

    pub fn load_from_path(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let path = path.as_ref();
        let source = fs::read_to_string(path)
            .with_context(|| format!("read PUBG offsets config {}", path.display()))?;
        Self::from_json_str(&source)
            .with_context(|| format!("parse PUBG offsets config {}", path.display()))
    }

    pub fn from_json_str(source: &str) -> anyhow::Result<Self> {
        let root: Value = serde_json::from_str(source).context("parse JSON")?;
        Self::from_json_value(&root)
    }

    pub fn from_json_value(root: &Value) -> anyhow::Result<Self> {
        let root_object = root
            .as_object()
            .context("PUBG offsets config root must be a JSON object")?;
        let offsets_object = root_object.get("offsets").and_then(Value::as_object);

        let mut offsets = Self::default();

        if let Some(value) = find_value(root_object, offsets_object, &["target_version", "version"])
        {
            offsets.target_version = Some(parse_string(value, "target_version")?);
        }

        apply_u64(
            &mut offsets.decrypt_offset,
            root_object,
            offsets_object,
            &["xenuine_decrypt", "XenuineDecrypt", "decrypt_offset"],
        )?;
        apply_u64(
            &mut offsets.entry_offset,
            root_object,
            offsets_object,
            &["g_world", "GWorld", "entry_offset"],
        )?;
        apply_u64(
            &mut offsets.g_names_offset,
            root_object,
            offsets_object,
            &["g_names", "Names", "g_names_offset"],
        )?;
        apply_u64(
            &mut offsets.elements_per_chunk,
            root_object,
            offsets_object,
            &["elements_per_chunk", "ElementsPerChunk"],
        )?;
        apply_u64(
            &mut offsets.game_instance,
            root_object,
            offsets_object,
            &["game_instance", "GameInstance"],
        )?;
        apply_u64(
            &mut offsets.local_players,
            root_object,
            offsets_object,
            &["local_players", "LocalPlayers"],
        )?;
        apply_u64(
            &mut offsets.actors,
            root_object,
            offsets_object,
            &["actors", "Actors"],
        )?;
        apply_u64(
            &mut offsets.component_location,
            root_object,
            offsets_object,
            &["component_location", "ComponentLocation"],
        )?;
        apply_u64(
            &mut offsets.current_level,
            root_object,
            offsets_object,
            &["current_level", "CurrentLevel"],
        )?;
        apply_u64(
            &mut offsets.player_controller,
            root_object,
            offsets_object,
            &["player_controller", "PlayerController"],
        )?;
        apply_u64(
            &mut offsets.player_camera_manager,
            root_object,
            offsets_object,
            &["player_camera_manager", "PlayerCameraManager"],
        )?;
        apply_u64(
            &mut offsets.camera_pos,
            root_object,
            offsets_object,
            &["camera_pos", "CameraPos"],
        )?;
        apply_u64(
            &mut offsets.camera_rot,
            root_object,
            offsets_object,
            &["camera_rot", "CameraRot"],
        )?;
        apply_u64(
            &mut offsets.root_component,
            root_object,
            offsets_object,
            &["root_component", "RootComponent"],
        )?;
        apply_u64(
            &mut offsets.mesh,
            root_object,
            offsets_object,
            &["mesh", "Mesh"],
        )?;
        apply_u64(
            &mut offsets.actor_id,
            root_object,
            offsets_object,
            &["actor_id", "offset"],
        )?;
        apply_u64(
            &mut offsets.last_team_num,
            root_object,
            offsets_object,
            &["last_team_num", "LastTeamNum"],
        )?;
        apply_u64(
            &mut offsets.always_create_physics_state,
            root_object,
            offsets_object,
            &["always_create_physics_state", "bAlwaysCreatePhysicsState"],
        )?;

        apply_u64(
            &mut offsets.health,
            root_object,
            offsets_object,
            &["health", "Health"],
        )?;
        apply_u64(
            &mut offsets.health0,
            root_object,
            offsets_object,
            &["health0", "Health0"],
        )?;
        apply_u64(
            &mut offsets.health1,
            root_object,
            offsets_object,
            &["health1", "Health1"],
        )?;
        apply_u64(
            &mut offsets.health2,
            root_object,
            offsets_object,
            &["health2", "Health2"],
        )?;
        apply_u64(
            &mut offsets.health3,
            root_object,
            offsets_object,
            &["health3", "Health3"],
        )?;
        apply_u64(
            &mut offsets.health4,
            root_object,
            offsets_object,
            &["health4", "Health4"],
        )?;
        apply_u64(
            &mut offsets.health5,
            root_object,
            offsets_object,
            &["health5", "Health5"],
        )?;
        apply_u64(
            &mut offsets.health6,
            root_object,
            offsets_object,
            &["health6", "Health6"],
        )?;

        if let Some(value) = find_value(
            root_object,
            offsets_object,
            &["health_xor_keys", "HealthXorKeys"],
        ) {
            offsets.health_xor_keys = parse_health_xor_keys(value)?;
        } else {
            apply_flat_health_keys(&mut offsets.health_xor_keys, root_object, offsets_object)?;
        }

        offsets.validate()?;
        Ok(offsets)
    }

    pub fn validate(&self) -> anyhow::Result<()> {
        ensure_nonzero(self.decrypt_offset, "xenuine_decrypt")?;
        ensure_nonzero(self.entry_offset, "g_world")?;
        ensure_nonzero(self.g_names_offset, "g_names")?;
        ensure_nonzero(self.elements_per_chunk, "elements_per_chunk")?;
        ensure_nonzero(self.game_instance, "game_instance")?;
        ensure_nonzero(self.actors, "actors")?;
        ensure_nonzero(self.current_level, "current_level")?;
        ensure_nonzero(self.player_camera_manager, "player_camera_manager")?;
        ensure_nonzero(self.camera_pos, "camera_pos")?;
        ensure_nonzero(self.camera_rot, "camera_rot")?;
        ensure_nonzero(self.mesh, "mesh")?;
        ensure_nonzero(self.last_team_num, "last_team_num")?;
        ensure_nonzero(
            self.always_create_physics_state,
            "always_create_physics_state",
        )?;
        ensure_nonzero(self.health4, "health4")?;
        Ok(())
    }
}

pub struct StatePubgOffsets(PubgOffsets);

impl StatePubgOffsets {
    pub fn values(&self) -> &PubgOffsets {
        &self.0
    }
}

impl Deref for StatePubgOffsets {
    type Target = PubgOffsets;

    fn deref(&self) -> &Self::Target {
        self.values()
    }
}

impl State for StatePubgOffsets {
    type Parameter = ();

    fn create(_states: &StateRegistry, _param: Self::Parameter) -> anyhow::Result<Self> {
        let offsets = PubgOffsets::load_from_env()?;
        if let Some(target_version) = &offsets.target_version {
            log::info!("Loaded PUBG offsets for target version {}", target_version);
        } else {
            log::info!("Loaded PUBG offsets");
        }

        Ok(Self(offsets))
    }

    fn cache_type() -> StateCacheType {
        StateCacheType::Persistent
    }
}

fn apply_u64(
    target: &mut u64,
    root: &Map<String, Value>,
    offsets: Option<&Map<String, Value>>,
    keys: &[&str],
) -> anyhow::Result<()> {
    let Some(value) = find_value(root, offsets, keys) else {
        return Ok(());
    };

    *target = parse_u64(value, keys[0])?;
    Ok(())
}

fn apply_flat_health_keys(
    target: &mut [u32; 16],
    root: &Map<String, Value>,
    offsets: Option<&Map<String, Value>>,
) -> anyhow::Result<()> {
    let mut parsed = *target;
    let mut seen = 0;

    for (index, slot) in parsed.iter_mut().enumerate() {
        let key = format!("HealthXorKeys{}", index);
        let Some(value) = find_value_by_name(root, offsets, &key) else {
            continue;
        };

        *slot = parse_u32(value, &key)?;
        seen += 1;
    }

    if seen > 0 && seen != target.len() {
        bail!(
            "expected all {} HealthXorKeys entries when using flat health key fields, got {}",
            target.len(),
            seen
        );
    }

    if seen == target.len() {
        *target = parsed;
    }

    Ok(())
}

fn parse_health_xor_keys(value: &Value) -> anyhow::Result<[u32; 16]> {
    let values = value
        .as_array()
        .context("health_xor_keys must be an array")?;
    if values.len() != 16 {
        bail!("health_xor_keys must contain exactly 16 entries");
    }

    let mut result = [0u32; 16];
    for (index, value) in values.iter().enumerate() {
        result[index] = parse_u32(value, &format!("health_xor_keys[{index}]"))?;
    }
    Ok(result)
}

fn find_value<'a>(
    root: &'a Map<String, Value>,
    offsets: Option<&'a Map<String, Value>>,
    keys: &[&str],
) -> Option<&'a Value> {
    offsets
        .and_then(|object| keys.iter().find_map(|key| object.get(*key)))
        .or_else(|| keys.iter().find_map(|key| root.get(*key)))
}

fn find_value_by_name<'a>(
    root: &'a Map<String, Value>,
    offsets: Option<&'a Map<String, Value>>,
    key: &str,
) -> Option<&'a Value> {
    offsets
        .and_then(|object| object.get(key))
        .or_else(|| root.get(key))
}

fn parse_string(value: &Value, key: &str) -> anyhow::Result<String> {
    value
        .as_str()
        .map(str::to_string)
        .with_context(|| format!("{key} must be a string"))
}

fn parse_u32(value: &Value, key: &str) -> anyhow::Result<u32> {
    let value = parse_u64(value, key)?;
    u32::try_from(value).with_context(|| format!("{key} does not fit into u32"))
}

fn parse_u64(value: &Value, key: &str) -> anyhow::Result<u64> {
    match value {
        Value::Number(number) => number
            .as_u64()
            .with_context(|| format!("{key} must be an unsigned integer")),
        Value::String(text) => parse_int_text(text, key),
        _ => bail!("{key} must be a number or hexadecimal string"),
    }
}

fn parse_int_text(text: &str, key: &str) -> anyhow::Result<u64> {
    let text = text.trim().replace('_', "");
    let parsed = if let Some(hex) = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
        u64::from_str_radix(hex, 16)
    } else {
        text.parse::<u64>()
    };

    parsed.with_context(|| format!("{key} contains an invalid integer value"))
}

fn ensure_nonzero(value: u64, key: &str) -> anyhow::Result<()> {
    if value == 0 {
        bail!("{key} must not be zero");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        PubgOffsets,
        DEFAULT_TARGET_VERSION,
    };

    #[test]
    fn default_offsets_are_valid() {
        let offsets = PubgOffsets::default();
        assert_eq!(
            offsets.target_version.as_deref(),
            Some(DEFAULT_TARGET_VERSION)
        );
        offsets.validate().unwrap();
    }

    #[test]
    fn parses_nested_hex_overrides() {
        let offsets = PubgOffsets::from_json_str(
            r#"{
                "target_version": "test-build",
                "offsets": {
                    "xenuine_decrypt": "0x1000",
                    "g_world": "0x2000",
                    "g_names": "0x3000",
                    "elements_per_chunk": "0x40",
                    "health4": "0x44",
                    "health_xor_keys": [
                        "0x01", "0x02", "0x03", "0x04",
                        "0x05", "0x06", "0x07", "0x08",
                        "0x09", "0x0A", "0x0B", "0x0C",
                        "0x0D", "0x0E", "0x0F", "0x10"
                    ]
                }
            }"#,
        )
        .unwrap();

        assert_eq!(offsets.target_version.as_deref(), Some("test-build"));
        assert_eq!(offsets.decrypt_offset, 0x1000);
        assert_eq!(offsets.entry_offset, 0x2000);
        assert_eq!(offsets.g_names_offset, 0x3000);
        assert_eq!(offsets.elements_per_chunk, 0x40);
        assert_eq!(offsets.current_level, 0x0110);
        assert_eq!(offsets.health4, 0x44);
        assert_eq!(offsets.health_xor_keys[15], 0x10);
    }

    #[test]
    fn parses_flat_offsets_txt_style_names() {
        let offsets = PubgOffsets::from_json_str(
            r#"{
                "XenuineDecrypt": "0x1000",
                "GWorld": "0x2000",
                "Names": "0x3000",
                "ElementsPerChunk": "64",
                "Health4": "68",
                "HealthXorKeys0": "0x01",
                "HealthXorKeys1": "0x02",
                "HealthXorKeys2": "0x03",
                "HealthXorKeys3": "0x04",
                "HealthXorKeys4": "0x05",
                "HealthXorKeys5": "0x06",
                "HealthXorKeys6": "0x07",
                "HealthXorKeys7": "0x08",
                "HealthXorKeys8": "0x09",
                "HealthXorKeys9": "0x0A",
                "HealthXorKeys10": "0x0B",
                "HealthXorKeys11": "0x0C",
                "HealthXorKeys12": "0x0D",
                "HealthXorKeys13": "0x0E",
                "HealthXorKeys14": "0x0F",
                "HealthXorKeys15": "0x10"
            }"#,
        )
        .unwrap();

        assert_eq!(offsets.decrypt_offset, 0x1000);
        assert_eq!(offsets.entry_offset, 0x2000);
        assert_eq!(offsets.g_names_offset, 0x3000);
        assert_eq!(offsets.elements_per_chunk, 64);
        assert_eq!(offsets.health4, 68);
        assert_eq!(offsets.health_xor_keys[0], 1);
        assert_eq!(offsets.health_xor_keys[15], 16);
    }

    #[test]
    fn rejects_partial_flat_health_keys() {
        let err = PubgOffsets::from_json_str(
            r#"{
                "HealthXorKeys0": "0x01",
                "HealthXorKeys1": "0x02"
            }"#,
        )
        .unwrap_err();

        assert!(err.to_string().contains("expected all 16"));
    }

    #[test]
    fn rejects_zero_required_offsets() {
        let err = PubgOffsets::from_json_str(r#"{ "XenuineDecrypt": "0x0" }"#).unwrap_err();
        assert!(err.to_string().contains("xenuine_decrypt"));
    }
}
