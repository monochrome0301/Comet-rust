fn hitbox_bounds(value: horizon_core::geometry::Aabb) -> horizon_core::geometry::Aabb {
    let expand = mod_comet_rs::hitbox_expand();
    if expand <= 0.0 {
        return value;
    }
    value.inflate(horizon_core::geometry::Vec3::new(expand, expand, expand))
}
