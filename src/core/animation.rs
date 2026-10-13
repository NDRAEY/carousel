use crate::{
    core::{
        assets::{AssetsCtxt, TextureId},
        ctxt::Ctxt,
    },
    ecs::{World, entity::EntityId},
    stage::basic::Puppet,
};

/// Defines a single animation
pub struct Animation(pub Vec<TextureId>);

/// Defines an animation command
pub enum AnimationCommand {
    /// Performs animation loop step
    Step(EntityId),
}

/// Defines a single draw call animation context
#[allow(unused)]
pub struct AnimationCtxt<'ctxt> {
    /// Assets context reference
    assets: &'ctxt AssetsCtxt,

    /// World context reference
    world: &'ctxt mut World,
}

/// Animation context implementation
impl<'ctxt> AnimationCtxt<'ctxt> {
    /// Creates new animation context
    pub fn new(ctxt: &'ctxt mut Ctxt) -> Self {
        Self {
            assets: &ctxt.assets,
            world: &mut ctxt.world,
        }
    }

    /// Performs a step of animation of a puppet.
    /// Handles animation looping.
    ///
    /// # Panics
    /// Panics when animation id is not valid.
    ///
    fn step(&mut self, id: EntityId) {
        if let Some(puppet) = self.world.get_mut::<Puppet>(id) {
            let animation = self.assets.get_animation(puppet.animation).expect(&format!(
                "invalid animation with id `{}` on puppet with id `{}`.",
                puppet.animation.0, id.0
            ));
            if animation.0.len() > puppet.frame + 1 {
                puppet.frame += 1;
            } else {
                puppet.frame = 0;
            }
        }
    }

    /// Performs a single command
    fn perform_command(&mut self, command: AnimationCommand) {
        match command {
            AnimationCommand::Step(id) => self.step(id),
        }
    }

    /// Performs all the passed animation commands
    pub fn perform(&mut self, queue: Vec<AnimationCommand>) {
        for command in queue {
            self.perform_command(command)
        }
    }
}
