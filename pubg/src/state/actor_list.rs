use std::collections::HashMap;

use anyhow::Context;
use raw_struct::{
    builtins::Ptr64,
    FromMemoryView,
};
use utils_state::{
    State,
    StateCacheType,
    StateRegistry,
};

use crate::{
    schema::{
        AActor,
        TArray,
        ULevel,
    },
    state::{
        StateDecrypt,
        StateGNameCache,
        StateWorld,
    },
    EncryptedPtr64,
    StatePubgHandle,
    StatePubgMemory,
    StatePubgOffsets,
};

const MAX_ACTOR_COUNT: usize = 16_384;
const MAX_ACTOR_SCAN_WARNINGS: usize = 5;

pub struct StateActorLists {
    pub actors: HashMap<u32, Vec<(u64, Ptr64<dyn AActor>)>>,
}

impl State for StateActorLists {
    type Parameter = ();

    fn create(states: &StateRegistry, _: Self::Parameter) -> anyhow::Result<Self> {
        let memory = states.resolve::<StatePubgMemory>(())?;
        let decrypt = states.resolve::<StateDecrypt>(())?;
        let u_world = states.resolve::<StateWorld>(())?;
        let mut gname_cache = states.resolve_mut::<StateGNameCache>(())?;
        let pubg_handle = states.resolve::<StatePubgHandle>(())?;
        let offsets = states.resolve::<StatePubgOffsets>(())?;

        let u_level_ptr = EncryptedPtr64::<dyn ULevel>::read_object(
            memory.view(),
            u_world.reference_address() + offsets.current_level,
        )
        .map_err(|err| anyhow::anyhow!("{}", err))
        .context("read UWorld.CurrentLevel encrypted pointer")?;
        let u_level = u_level_ptr
            .value_reference(memory.view_arc(), &decrypt)
            .context("decrypted ULevel pointer is null")?;

        let actor_array_ptr = EncryptedPtr64::<dyn TArray<Ptr64<dyn AActor>>>::read_object(
            memory.view(),
            u_level.reference_address() + offsets.actors,
        )
        .map_err(|err| anyhow::anyhow!("{}", err))
        .context("read ULevel.Actors encrypted pointer")?;
        let actor_array = actor_array_ptr
            .value_reference(memory.view_arc(), &decrypt)
            .context("decrypted actor array pointer is null")?;

        let mut current_actors: HashMap<u32, Vec<(u64, Ptr64<dyn AActor>)>> = HashMap::new();
        let actor_count = actor_array.count()? as usize;
        if actor_count > MAX_ACTOR_COUNT {
            anyhow::bail!(
                "actor array count {} exceeds safety limit {}",
                actor_count,
                MAX_ACTOR_COUNT
            );
        }

        // Scan through all actors and collect the ones we want to cache
        let actor_ptrs = actor_array
            .data()?
            .elements(memory.view(), 0..actor_count)
            .context("read actor pointer array")?;

        let mut skipped_actor_errors = 0usize;
        for actor_ptr in actor_ptrs {
            if actor_ptr.is_null() {
                continue;
            }

            let actor = match actor_ptr.value_reference(memory.view_arc()) {
                Some(actor) => actor,
                None => continue,
            };

            let actor_id =
                match u32::read_object(memory.view(), actor.reference_address() + offsets.actor_id)
                    .map_err(|err| anyhow::anyhow!("{}", err))
                    .context("read actor id")
                {
                    Ok(actor_id) => actor_id,
                    Err(err) => {
                        skipped_actor_errors += 1;
                        if skipped_actor_errors <= MAX_ACTOR_SCAN_WARNINGS {
                            log::debug!("Skipping actor with unreadable id: {:#}", err);
                        }
                        continue;
                    }
                };

            let name = match gname_cache.get_gname_by_id(
                &decrypt,
                &pubg_handle,
                &memory,
                offsets.values(),
                actor_id,
            ) {
                Ok(name) => name,
                Err(err) => {
                    skipped_actor_errors += 1;
                    if skipped_actor_errors <= MAX_ACTOR_SCAN_WARNINGS {
                        log::debug!(
                            "Skipping actor {} with unresolved name: {:#}",
                            actor_id,
                            err
                        );
                    }
                    continue;
                }
            };

            if name != "PlayerFemale_A_C" && name != "PlayerMale_A_C" {
                continue;
            }

            let actor_addr = actor.reference_address();

            current_actors
                .entry(actor_id)
                .or_default()
                .push((actor_addr, actor_ptr.clone()));
        }
        if skipped_actor_errors > MAX_ACTOR_SCAN_WARNINGS {
            log::debug!(
                "Skipped {} actors with read/name errors while scanning",
                skipped_actor_errors
            );
        }

        Ok(Self {
            actors: current_actors,
        })
    }

    fn cache_type() -> StateCacheType {
        StateCacheType::Volatile
    }
}
