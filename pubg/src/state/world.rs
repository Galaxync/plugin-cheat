use std::ops::Deref;

use anyhow::Context;
use raw_struct::{
    FromMemoryView,
    Reference,
};
use utils_state::{
    State,
    StateCacheType,
    StateRegistry,
};

use crate::{
    schema::UWorld,
    state::StateDecrypt,
    EncryptedPtr64,
    Module,
    StatePubgHandle,
    StatePubgMemory,
    StatePubgOffsets,
};

pub struct StateWorld(Reference<dyn UWorld>);
impl State for StateWorld {
    type Parameter = ();

    fn create(states: &StateRegistry, _: Self::Parameter) -> anyhow::Result<Self> {
        let handle = states.resolve::<StatePubgHandle>(())?;
        let memory = states.resolve::<StatePubgMemory>(())?;
        let decrypt = states.resolve::<StateDecrypt>(())?;
        let offsets = states.resolve::<StatePubgOffsets>(())?;

        let entry_address = handle.memory_address(Module::Game, offsets.entry_offset)?;
        let u_world_ptr = EncryptedPtr64::<dyn UWorld>::read_object(memory.view(), entry_address)
            .map_err(|err| anyhow::anyhow!("{}", err))
            .context("read GWorld encrypted pointer")?;
        let u_world = u_world_ptr
            .value_reference(memory.view_arc(), &decrypt)
            .context("decrypted UWorld pointer is null")?;

        Ok(Self(u_world))
    }

    fn cache_type() -> StateCacheType {
        StateCacheType::Volatile
    }
}

impl Deref for StateWorld {
    type Target = Reference<dyn UWorld>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
