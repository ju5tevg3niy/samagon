use std::rc::Rc;

use samagon_safevec::{GenIdx, SafeVec};

use crate::math::Vec2f;

use super::core::SmgnRenderer;

#[derive(Debug)]
pub struct TextureComponent<R>
where
    R: SmgnRenderer,
{
    pub handle: Rc<R::TextureHandle>,
}

#[derive(Debug)]
pub struct Position2DComponent {
    pub pos: Vec2f,
}

#[derive(Debug)]
pub struct World<R>
where
    R: SmgnRenderer,
{
    entities: SafeVec<Option<GenIdx>>,
    pub position2d: SafeVec<Option<Position2DComponent>>,
    pub textures: SafeVec<Option<TextureComponent<R>>>,
}

impl<R> Default for World<R>
where
    R: SmgnRenderer,
{
    fn default() -> Self {
        Self {
            entities: Default::default(),
            position2d: Default::default(),
            textures: SafeVec::new(),
        }
    }
}

impl<R> World<R>
where
    R: SmgnRenderer,
{
    pub fn create(&mut self) -> GenIdx {
        let new_entity_idx = self.entities.push(None);

        assert_eq!(new_entity_idx, self.position2d.push(None));
        assert_eq!(new_entity_idx, self.textures.push(None));

        *self
            .entities
            .get_mut(new_entity_idx)
            .expect("new entity should exist") = Some(new_entity_idx);

        new_entity_idx
    }
}
