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
        APlayerCameraManager,
        APlayerController,
        GameInstance,
        ULocalPlayer,
    },
    state::{
        ensure_finite_vec3,
        StateDecrypt,
        StateWorld,
    },
    EncryptedPtr64,
    StatePubgMemory,
    StatePubgOffsets,
};

pub struct StateLocalPlayerInfo {
    pub controller_address: u64,
    pub location: [f32; 3],
    pub rotation: [f32; 3],
}

impl State for StateLocalPlayerInfo {
    type Parameter = ();

    fn create(states: &StateRegistry, _: Self::Parameter) -> anyhow::Result<Self> {
        let memory = states.resolve::<StatePubgMemory>(())?;
        let decrypt = states.resolve::<StateDecrypt>(())?;
        let u_world = states.resolve::<StateWorld>(())?;
        let offsets = states.resolve::<StatePubgOffsets>(())?;

        let game_instance_ptr = EncryptedPtr64::<dyn GameInstance>::read_object(
            memory.view(),
            u_world.reference_address() + offsets.game_instance,
        )
        .map_err(|err| anyhow::anyhow!("{}", err))
        .context("read UWorld.GameInstance encrypted pointer")?;
        let game_instance = game_instance_ptr
            .value_reference(memory.view_arc(), &decrypt)
            .context("game_instance nullptr")?;

        let local_player_ptr = Ptr64::<EncryptedPtr64<dyn ULocalPlayer>>::read_object(
            memory.view(),
            game_instance.reference_address() + offsets.local_players,
        )
        .map_err(|err| anyhow::anyhow!("{}", err))
        .context("read GameInstance.LocalPlayers pointer")?;
        let local_player = local_player_ptr
            .read_value(memory.view())
            .context("read first local player encrypted pointer")?
            .context("local_player1 nullptr")?
            .value_reference(memory.view_arc(), &decrypt)
            .context("local_player2 nullptr")?;

        let local_player_controller_ptr = EncryptedPtr64::<dyn APlayerController>::read_object(
            memory.view(),
            local_player.reference_address() + offsets.player_controller,
        )
        .map_err(|err| anyhow::anyhow!("{}", err))
        .context("read LocalPlayer.PlayerController encrypted pointer")?;
        let local_player_controller = local_player_controller_ptr
            .value_reference(memory.view_arc(), &decrypt)
            .context("local_player_controller nullptr")?;

        let controller_address = local_player_controller.reference_address();

        let player_camera_manager_ptr = Ptr64::<dyn APlayerCameraManager>::read_object(
            memory.view(),
            local_player_controller.reference_address() + offsets.player_camera_manager,
        )
        .map_err(|err| anyhow::anyhow!("{}", err))
        .context("read PlayerController.PlayerCameraManager pointer")?;
        let player_camera_manager = player_camera_manager_ptr
            .value_reference(memory.view_arc())
            .context("player_camera_manager nullptr")?;

        let location = <[f32; 3]>::read_object(
            memory.view(),
            player_camera_manager.reference_address() + offsets.camera_pos,
        )
        .map_err(|err| anyhow::anyhow!("{}", err))
        .context("read camera position")?;
        let rotation = <[f32; 3]>::read_object(
            memory.view(),
            player_camera_manager.reference_address() + offsets.camera_rot,
        )
        .map_err(|err| anyhow::anyhow!("{}", err))
        .context("read camera rotation")?;
        let location = ensure_finite_vec3(location, "camera position")?;
        let rotation = ensure_finite_vec3(rotation, "camera rotation")?;

        Ok(Self {
            controller_address,
            location,
            rotation,
        })
    }

    fn cache_type() -> StateCacheType {
        StateCacheType::Volatile
    }
}
