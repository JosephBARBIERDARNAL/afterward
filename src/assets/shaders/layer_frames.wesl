// A background layer that plays frames: its image a grid of them, each drawn
// over one region of the tile. Shared by every material that draws the
// skyline's layers, so a moving shape is laid the same way whatever lights or
// wakes it.
// Imported by its asset path: `import package::shaders::layer_frames::frame_uv;`.

// Where to sample the layer's image for `uv` on the tile at `time`, and
// whether the region shows there at all (z: 1 inside, 0 outside).
//
// `frames`: how many, how many a second, how many to a row of the image, and
// how far on the region moves on each stride, in parts of the tile.
// `region`: where on the tile a frame is drawn, its left, top, width and
// height in parts of the tile; one past the tile's right edge wraps round.
// `stride_frames`: how many frames one stride takes.
fn frame_uv(
    uv: vec2<f32>,
    time: f32,
    frames: vec4<f32>,
    region: vec4<f32>,
    stride_frames: f32,
) -> vec3<f32> {
    // Each time a stride's frames start over, the region has walked on a
    // stride, wrapping round the tile.
    let played = floor(time * frames.y);
    let walked = floor(played / stride_frames) * frames.w;
    let along = fract(uv.x - region.x - walked);
    let local = vec2<f32>(along, uv.y - region.y) / region.zw;
    // Masked rather than returned from, so the caller's samples stay in
    // uniform control flow.
    let shown = select(0.0, 1.0, all(local >= vec2<f32>(0.0)) && all(local < vec2<f32>(1.0)));
    let columns = frames.z;
    let frame = played % frames.x;
    let cell = vec2<f32>(frame % columns, floor(frame / columns));
    let sampled = (cell + clamp(local, vec2<f32>(0.0), vec2<f32>(1.0)))
        / vec2<f32>(columns, ceil(frames.x / columns));
    return vec3<f32>(sampled, shown);
}
