use std::collections::HashMap;

use anyhow::Context;
use raw_struct::FromMemoryView;
use utils_state::{
    State,
    StateCacheType,
    StateRegistry,
};

use crate::{
    schema::{
        CStringUtil,
        PtrCStr,
    },
    state::StateDecrypt,
    Module,
    PubgOffsets,
    StatePubgHandle,
    StatePubgMemory,
};

pub struct StateGNameCache {
    cache: HashMap<u32, String>,
}

impl State for StateGNameCache {
    type Parameter = ();

    fn create(_states: &StateRegistry, _param: Self::Parameter) -> anyhow::Result<Self> {
        Ok(Self {
            cache: HashMap::new(),
        })
    }

    fn cache_type() -> StateCacheType {
        StateCacheType::Persistent
    }
}

impl StateGNameCache {
    pub fn new() -> Self {
        Self {
            cache: HashMap::new(),
        }
    }

    #[inline]
    pub fn get_gname_by_id(
        &mut self,
        decrypt: &StateDecrypt,
        pubg_handle: &StatePubgHandle,
        memory: &StatePubgMemory,
        offsets: &PubgOffsets,
        id: u32,
    ) -> anyhow::Result<String> {
        let decrypted_id = StateDecrypt::decrypt_c_index(id);

        // Fast path - try cache lookup first
        {
            if let Some(name) = self.get(decrypted_id) {
                return Ok(name);
            }
        }

        // Slow path - cache miss, need to resolve name
        unsafe {
            let g_names_address = decrypt.decrypt(
                u64::read_object(
                    memory.view(),
                    decrypt.decrypt(
                        u64::read_object(
                            memory.view(),
                            pubg_handle.memory_address(Module::Game, offsets.g_names_offset)?,
                        )
                        .map_err(|err| anyhow::anyhow!("{}", err))
                        .context("read encrypted GNames root pointer")?,
                    ),
                )
                .map_err(|err| anyhow::anyhow!("{}", err))
                .context("read encrypted GNames table pointer")?,
            );
            if g_names_address == 0 {
                anyhow::bail!("decrypted GNames table pointer is null");
            }
            let f_name_ptr = u64::read_object(
                memory.view(),
                g_names_address + ((decrypted_id as u64) / offsets.elements_per_chunk) * 8,
            )
            .map_err(|err| anyhow::anyhow!("{}", err))
            .with_context(|| format!("read FName chunk pointer for id {}", decrypted_id))?
                as u64;
            if f_name_ptr == 0 {
                anyhow::bail!("FName chunk pointer is null for id {}", decrypted_id);
            }
            let f_name = PtrCStr::read_object(
                memory.view(),
                f_name_ptr + ((decrypted_id as u64) % offsets.elements_per_chunk) * 8,
            )
            .map_err(|err| anyhow::anyhow!("{}", err))
            .with_context(|| format!("read FName entry pointer for id {}", decrypted_id))?;
            let name = f_name
                .read_string(memory.view(), 0x10)?
                .with_context(|| format!("FName string pointer is null for id {}", decrypted_id))?;

            self.insert(decrypted_id, name.clone());
            Ok(name)
        }
    }

    pub fn get(&self, id: u32) -> Option<String> {
        self.cache.get(&id).cloned()
    }

    pub fn insert(&mut self, id: u32, name: String) {
        self.cache.insert(id, name);
    }
}
