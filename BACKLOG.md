# SCOP backlog

**M3 — ready for review.** Run `cargo run` for the 42 logo or
`cargo run -- path/to/model.obj` for another model. Use WASD to move,
the mouse to look around and the wheel to zoom. P toggles wireframe,
Enter releases the cursor and Escape exits.

Check off tasks as they are verified. Link each milestone's PR in its heading
and mark the milestone complete when the PR merges. Estimates are rough hours
of focused work, excluding bonuses.

## M1 — Rendering foundation · [Merged in #1](https://github.com/0xEDU/scop/pull/1)

- [x] Upgrade GLFW and image, and remove cgmath and c_str_macro.
- [x] Implement and test Vec3, Mat4 and the GPU vertex layout.
- [x] Separate reusable geometry, demo assets, rendering and window I/O.
- [x] Verify the textured cube demo, camera, wireframe toggle and resizing.

## M2 — Demo removal and OBJ parser · 5–8 h · [Merged in #3](https://github.com/0xEDU/scop/pull/3)

- [x] Remove the cube demo, its shaders and tutorial textures, and the image dependency.
- [x] Accept an optional OBJ path, default to `resources/42.obj` and print model statistics.
- [x] Parse positions, texture coordinates and normals into separate arrays.
- [x] Handle whitespace, comments and unsupported directives without panicking.
- [x] Support `v`, `v/vt`, `v//vn` and `v/vt/vn` face references, including negative indices.
- [x] Validate indices and triangulate convex polygons while preserving winding.
- [x] Report file errors clearly and include line numbers for malformed records.
- [x] Test missing and empty files, invalid references and all three supplied models.

**Done when** the parser runs without an OpenGL context and `resources/42.obj` yields
42 positions, 47 source faces and 76 triangles.

## M3 — Mesh processing and rendering · 4–6 h · [PR #4](https://github.com/0xEDU/scop/pull/4)

- [x] Compute bounds, center the model and fit it into the initial view.
- [x] Generate missing normals and assign distinguishable shades of gray per triangle.
- [x] Convert indexed geometry into renderable vertices and upload the mesh.
- [x] Restore the window and render the default logo or the model selected on the command line.

**Done when** `cargo run -- resources/42.obj` displays the centered grayscale
logo in perspective and another supplied model renders without code changes.

Verified all three supplied models in the release build. See the
[logo](docs/m3/logo.png) and [teapot](docs/m3/teapot.png) screenshots.

## M4 — Object transformations · 2–3 h

- [ ] Map controls for object rotation and translation on X, Y and Z.
- [ ] Keep the pivot at the model center, including after translation.
- [ ] Add frame-rate-independent automatic rotation, pause and reset controls.

**Done when** the logo spins around its center and all six transformations
work independently of camera movement.

## M5 — Textures and transitions · 5–8 h

- [ ] Implement a texture loader using the standard library.
- [ ] Use imported UVs when available and generate them for models without UVs.
- [ ] Include a cheerful texture for the defense.
- [ ] Use one key to fade between grayscale and texture in both directions.

**Done when** the logo can switch views smoothly, including reversing a fade
mid-transition without a visible jump.

## M6 — Robustness and evaluation · 3–5 h

- [x] Establish automated coverage for math, geometry, camera and input.
- [ ] Extend regression coverage through parsing, mesh processing and texture loading.
- [ ] Try additional Blender exports, malformed files and unusually scaled models.
- [ ] Check resize, minimize, restore, shutdown and GPU cleanup with imported models.
- [ ] Rehearse the mandatory demonstration on the target machine.

**Done when** all mandatory behaviors pass the rehearsal and invalid inputs
produce useful errors without panics.

## M7 — Documentation and delivery · 1–2 h

- [ ] Provide one command to check dependencies and install missing prerequisites where possible.
- [ ] Verify the Makefile and release build from a clean checkout.
- [ ] Add the required italicized 42 attribution as the first line of the root README.
- [ ] Include Description, Instructions and Resources, with controls, technical choices,
      references and a task-specific account of AI assistance.
- [ ] Audit dependencies against the subject and confirm required assets are tracked.

**Done when** a peer can build, run and exercise the viewer using only the
repository and its instructions.

## Bonus — after all mandatory requirements pass

- [ ] **10 points** — Handle complex polygons, including concave and non-coplanar
      faces. Check edge artifacts on the original teapot against the re-export.
- [ ] **5 points** — Improve texture mapping to reduce visible stretching.
- [ ] **Up to 10 points** — Evaluate extra features such as interactive lighting,
      free-camera controls and wireframe visualization on imported models.
