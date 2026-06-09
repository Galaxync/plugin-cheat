mod actor_list;
pub use actor_list::*;

mod local_player;
pub use local_player::*;

mod player;
pub use player::*;

mod world;
pub use world::*;

mod decrypt;
pub use decrypt::*;

mod gname_cache;
pub use gname_cache::*;

pub(crate) fn ensure_finite_vec3(value: [f32; 3], label: &str) -> anyhow::Result<[f32; 3]> {
    if value.iter().all(|item| item.is_finite()) {
        Ok(value)
    } else {
        anyhow::bail!("{} contains non-finite values: {:?}", label, value);
    }
}
