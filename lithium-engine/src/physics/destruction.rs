use crate::math::{Fragments, ShapeProperties};
use crate::{base, ecs};

pub const MAX_FRAGMENTS: usize = 128;

pub fn shatter<const N: usize>(
    world: &mut ecs::World<N>,
    entity_manager: &mut ecs::EntityManager,
    entity: ecs::Entity,
    min_fragment_area: f32,
) -> Result<std::ops::Range<ecs::Entity>, base::EngineError> {
    let shape = world
        .engine
        .body
        .get(entity)
        .ok_or(base::ComponentError::ComponentNotFound(entity))?
        .shape();

    let mass = world
        .engine
        .translation
        .get(entity)
        .ok_or(base::ComponentError::ComponentNotFound(entity))?
        .mass();
    let area = shape.area();

    let density = mass / area;

    let start_entity = entity_manager.current();
    let fragments = shape.fragments(min_fragment_area, Some(MAX_FRAGMENTS))?;

    if fragments.is_empty() {
        return Ok(start_entity..start_entity);
    }

    let transform = world.engine.transform.get(entity).cloned();
    let rotation_matrix = world.engine.rotation_matrix.get(entity).cloned();
    let translation = world.engine.translation.get(entity).cloned();
    let rotation = world.engine.rotation.get(entity).cloned();
    let surface = world.engine.surface.get(entity).cloned();
    let body = world.engine.body.get(entity).cloned();
    let material = world.engine.material.get(entity).cloned();

    for fragment in fragments {
        let fragment_entity = entity_manager.create();
        let fragment_mass = fragment.area() * density;

        if let Some(transform) = &transform {
            world.engine.transform.insert(fragment_entity, transform.clone()).unwrap();
        };
        if let Some(rotation_matrix) = &rotation_matrix {
            world
                .engine
                .rotation_matrix
                .insert(fragment_entity, rotation_matrix.clone())
                .unwrap();
        };
        if let Some(translation) = &translation {
            let mut fragment_translation = translation.clone();
            fragment_translation.set_mass(fragment_mass)?;
            world.engine.translation.insert(fragment_entity, fragment_translation).unwrap();
        };
        if let Some(rotation) = &rotation {
            let mut fragment_rotation = rotation.clone();
            fragment_rotation.set_inertia(fragment.inertia(fragment_mass))?;
            world.engine.rotation.insert(fragment_entity, fragment_rotation).unwrap();
        };
        if let Some(surface) = &surface {
            let mut fragment_surface = surface.clone();
            fragment_surface.destruction_mode = ecs::DestructionMode::Indestructible;
            world.engine.surface.insert(fragment_entity, fragment_surface).unwrap();
        };
        if let Some(_) = &body {
            let fragment_body = ecs::Body::new(fragment);
            world.engine.body.insert(fragment_entity, fragment_body).unwrap();
        };
        if let Some(material) = &material {
            world.engine.material.insert(fragment_entity, material.clone()).unwrap();
        };
    }

    world.remove_entity(entity);
    Ok(start_entity..entity_manager.current())
}

pub fn explode<const N: usize>(
    world: &mut ecs::World<N>,
    entity_manager: &mut ecs::EntityManager,
    entity: ecs::Entity,
    min_fragment_area: f32,
    force: f32,
) -> Result<(), base::EngineError> {
    let centroid = world
        .engine
        .body
        .get(entity)
        .ok_or(base::ComponentError::ComponentNotFound(entity))?
        .centroid();

    let entity_range = shatter(world, entity_manager, entity, min_fragment_area)?;

    for fragment_entity in entity_range {
        let fragment_centroid = world
            .engine
            .body
            .get(fragment_entity)
            .ok_or(base::ComponentError::ComponentNotFound(fragment_entity))?
            .centroid();

        let fragment_force = fragment_centroid.sub(centroid).scale(force);

        world
            .engine
            .translation
            .get_mut(fragment_entity)
            .ok_or(base::ComponentError::ComponentNotFound(entity))?
            .apply_force(fragment_force);
    }

    Ok(())
}

pub fn destroy<const N: usize>(
    world: &mut ecs::World<N>,
    entity_manager: &mut ecs::EntityManager,
    entity: ecs::Entity,
    _collision_force: Option<f32>,
) -> Result<(), base::EngineError> {
    match world.engine.surface.get(entity).unwrap().destruction_mode {
        ecs::DestructionMode::Indestructible => return Ok(()),
        ecs::DestructionMode::Crack => unimplemented!(),
        ecs::DestructionMode::Shatter { min_fragment_area } => shatter(world, entity_manager, entity, min_fragment_area).map(|_| ()),
        ecs::DestructionMode::Explode { min_fragment_area, force } => explode(world, entity_manager, entity, min_fragment_area, force),
    }
}
