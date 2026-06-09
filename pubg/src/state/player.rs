use std::hash::Hash;

use anyhow::Context;
use raw_struct::{
    builtins::Ptr64,
    FromMemoryView,
    Reference,
};
use utils_state::{
    State,
    StateCacheType,
    StateRegistry,
};

use crate::{
    schema::{
        ACharacter,
        USceneComponent,
        USkeletalMeshComponent,
    },
    state::ensure_finite_vec3,
    PubgOffsets,
    StatePubgMemory,
    StatePubgOffsets,
};

pub struct StatePlayerInfoParams {
    pub character: Reference<dyn ACharacter>,
    pub root_component: Reference<dyn USceneComponent>,
}

impl PartialEq for StatePlayerInfoParams {
    fn eq(&self, other: &Self) -> bool {
        self.character.reference_address() == other.character.reference_address()
            && self.root_component.reference_address() == other.root_component.reference_address()
    }
}

impl Hash for StatePlayerInfoParams {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.character.reference_address().hash(state);
        self.root_component.reference_address().hash(state);
    }
}

#[derive(Debug, Clone)]
pub struct StatePlayerInfo {
    pub position: [f32; 3],
    pub health: u32,
    pub physics_state: u8,
}

impl StatePlayerInfo {
    pub fn new() -> Self {
        Self {
            position: [0.0; 3],
            health: 0,
            physics_state: 0,
        }
    }

    /// Applies PUBG's byte-wise health XOR stream.
    ///
    /// The operation is symmetric: applying it twice with the same offset and
    /// key table restores the original bytes.
    pub fn decrypt_player_health(value: &mut [u8], offset: u32, xor_keys: &[u32; 16]) {
        let xor_keys =
            unsafe { std::slice::from_raw_parts((xor_keys as *const u32) as *const u8, 64) };
        let size = value.len() as u32;
        for i in 0..size as usize {
            value[i] ^= xor_keys[(i as u32 + offset) as usize & 0x3F];
        }
    }

    pub fn get_health(
        actor: Reference<dyn ACharacter>,
        memory: &StatePubgMemory,
        offsets: &PubgOffsets,
    ) -> anyhow::Result<f32> {
        let actor_address = actor.reference_address();
        let b_health_flag = u8::read_object(memory.view(), actor_address + offsets.health0)
            .map_err(|err| anyhow::anyhow!("{}", err))
            .context("read character health flag")?
            != 3;
        let b_health1 = u32::read_object(memory.view(), actor_address + offsets.health1)
            .map_err(|err| anyhow::anyhow!("{}", err))
            .context("read character health state")?
            != 0;

        if b_health_flag && b_health1 {
            let b_is_encrypted = u8::read_object(memory.view(), actor_address + offsets.health5)
                .map_err(|err| anyhow::anyhow!("{}", err))
                .context("read character health encrypted flag")?
                != 0;
            let health3 = u8::read_object(memory.view(), actor_address + offsets.health3)
                .map_err(|err| anyhow::anyhow!("{}", err))
                .context("read character health dynamic offset")?;

            let mut health4 = f32::read_object(
                memory.view(),
                health3 as u64 + actor_address + offsets.health4,
            )
            .map_err(|err| anyhow::anyhow!("{}", err))
            .context("read character primary health")?;

            if b_is_encrypted {
                let mut health4_bytes = health4.to_le_bytes();
                let health6 = u32::read_object(memory.view(), actor_address + offsets.health6)
                    .map_err(|err| anyhow::anyhow!("{}", err))
                    .context("read character health xor offset")?;
                Self::decrypt_player_health(&mut health4_bytes, health6, &offsets.health_xor_keys);
                health4 = f32::from_le_bytes(health4_bytes);
            }

            if !health4.is_finite() {
                anyhow::bail!("character health is not finite: {}", health4);
            }
            Ok(health4)
        } else {
            let health = f32::read_object(memory.view(), actor_address + offsets.health2)
                .map_err(|err| anyhow::anyhow!("{}", err))
                .context("read character fallback health")?;
            if !health.is_finite() {
                anyhow::bail!("character fallback health is not finite: {}", health);
            }
            Ok(health)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::StatePlayerInfo;
    use crate::PubgOffsets;

    #[test]
    fn health_xor_decryption_is_symmetric() {
        let offsets = PubgOffsets::default();
        let original = [0x00, 0x01, 0x7F, 0x80, 0xFE, 0xFF, 0x42, 0x99];
        let mut value = original;

        StatePlayerInfo::decrypt_player_health(&mut value, 0x12, &offsets.health_xor_keys);
        assert_ne!(value, original);

        StatePlayerInfo::decrypt_player_health(&mut value, 0x12, &offsets.health_xor_keys);
        assert_eq!(value, original);
    }

    #[test]
    fn health_xor_offset_wraps_over_64_key_bytes() {
        let offsets = PubgOffsets::default();
        let mut direct = [0xAA, 0xBB, 0xCC, 0xDD];
        let mut wrapped = direct;

        StatePlayerInfo::decrypt_player_health(&mut direct, 3, &offsets.health_xor_keys);
        StatePlayerInfo::decrypt_player_health(&mut wrapped, 67, &offsets.health_xor_keys);

        assert_eq!(direct, wrapped);
    }
}

impl State for StatePlayerInfo {
    type Parameter = StatePlayerInfoParams;

    fn create(states: &StateRegistry, params: Self::Parameter) -> anyhow::Result<Self> {
        let memory = states.resolve::<StatePubgMemory>(())?;
        let offsets = states.resolve::<StatePubgOffsets>(())?;

        let mesh_ptr = Ptr64::<dyn USkeletalMeshComponent>::read_object(
            memory.view(),
            params.character.reference_address() + offsets.mesh,
        )
        .map_err(|err| anyhow::anyhow!("{}", err))
        .context("read character mesh pointer")?;
        let mesh = mesh_ptr.value_reference(memory.view_arc());
        let physics_state = match mesh {
            Some(mesh) => u8::read_object(
                memory.view(),
                mesh.reference_address() + offsets.always_create_physics_state,
            )
            .map_err(|err| anyhow::anyhow!("{}", err))
            .context("read mesh physics state")?,
            None => 0,
        };

        let health = Self::get_health(params.character, &memory, offsets.values())?;
        let health = health as u32;

        let relative_location = <[f32; 3]>::read_object(
            memory.view(),
            params.root_component.reference_address() + offsets.component_location,
        )
        .map_err(|err| anyhow::anyhow!("{}", err))
        .context("read root component location")?;
        let relative_location = ensure_finite_vec3(relative_location, "root component location")?;

        Ok(Self {
            position: relative_location,
            health,
            physics_state,
        })
    }

    fn cache_type() -> StateCacheType {
        StateCacheType::Volatile
    }
}
