# Changelog

All notable changes to ProjectCAD. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow [Semantic Versioning](https://semver.org/).

## [0.4.0] - 2026-11-28

### Changed
- Game-engine layout, modelled on Roblox Studio: a ribbon of tabs (Home, Sketch, Annotate, Architecture, Modify, Model, Assembly) with icon buttons in captioned groups replaces the tool column, and the current tool's settings sit in the ribbon; an Explorer tree on the left (sketches, entities, features, components, layers, parameters, with search) replaces the Objects list; the right panel has a title bar; an Output panel at the bottom logs every status message; a tab strip over the view holds the document tab and the 2D and 3D tabs; quick Undo, Redo and Save buttons sit left of the ribbon tabs
- MCP mode opens a 1600 x 1000 window (was 1280 x 800), so the view between the new panels still shows the area scripts draw in; 3D pixel picks in the test scripts were moved to match
- The tool column is grouped under folding headings (Draw, Annotate, Architecture, Modify, Transform, Tool options, Primitives, Snap); the settings of the current tool sit under Tool options
- Every panel heading folds its section with a click; the Model panel's feature buttons are grouped (Extrude and revolve, Fillet and chamfer, Patterns and mirror, Sweep and loft, Shell and draft, Mechanical parts, Feature list)

### Added
- DWG import and export (File > **Import DWG...**, **Export DWG...**, DWG 2018) through the acadrust library (MPL-2.0, unmodified), with the same entities as DXF
- Spreadsheet (FreeCAD Spreadsheet): a Spreadsheet tab with cells A1 to Z999, a formula bar, numbers with units, formulas with cell references, parameters and functions, text, aliased cells as model parameters, and CSV export of the values
- Drawings of the 3D model (FreeCAD TechDraw): viewports that show the Front, Top, Right, Left, Back, Bottom or Iso view of the bodies with hidden lines found by ray casting, section views with a hatched cut, overall dimensions, **Standard views** (Top, Iso, Front, Right on one sheet), a title block, and **Plot to SVG...** besides PDF
- Blocks (CADCraft BLOCK / INSERT): **Create block** from the selection with `{TAG=default}` texts as attributes, **Insert block** with a scale, attribute values, position, scale, angle and renaming in Properties, Explode, a Blocks node in the Explorer, and DXF BLOCK / INSERT / ATTDEF / ATTRIB export
- Paper-space layouts (CADCraft layouts, FreeCAD sheets): layout tabs over the view, A4 to A0 sheets, viewports with a sketch, a standard scale and a centre, and **Plot to PDF...** at the paper size with each viewport clipped
- Drafting (CADCraft): hot grips on the selection (Ctrl+click a grip, then Space cycles Stretch, Move, Rotate, Scale, Mirror), draw order (**Bring to front**, **Send to back**), a model-space **Width** for every entity and for new polylines, **Layer previous**, and **Gradient** hatches
- Drafting (CADCraft): **Table** (a grid of text cells edited in Properties), hatches with islands (select the boundary and the shapes inside it), and **Match layer** on the Modify tab
- Drafting (CADCraft): **Point** and **Donut** tools and shapes, **Break** (remove the piece of a curve between two points), multi-line text, and **To current layer** on the Modify tab; points export to DXF as POINT and import from it, donuts as a wide polyline
- Part design (FreeCAD Part / PartDesign): Cone, Torus, Wedge and Prism primitives and a Hole feature (plain, counterbore or countersink, optional 118 degree drill point) as part features with expression parameters, on the Model ribbon tab and in the Model panel's part list; a hole cuts the bodies against its sketch's normal; project file format 30
- Modify ribbon: Explode (rectangles and polylines into lines), Overkill (remove exact duplicates), Measure (length and area of the selection), Isolate layers and Restore layers
- Home > Panels and View > Explorer / Output show and hide the Explorer and Output panels
- A trailer in Portuguese (`docs/trailer/index.html`), built from app screenshots that `python docs/trailer/make_shots.py` captures through MCP

### Fixed
- MCP: a screenshot the renderer dropped is asked for again after 30 frames instead of failing after 30 s with "application did not respond"
- Windows: the app no longer hangs at start-up with no window on PCs whose Vulkan driver stalls (seen with Intel HD Graphics 630); it now draws with Direct3D 12, or OpenGL where Direct3D 12 is missing, and `WGPU_BACKEND=vulkan` still selects Vulkan

## [0.3.1] - 2026-11-25

### Fixed
- Windows: an error at start-up or a crash no longer closes the app without a word (0.3.0 has no console window); it is shown in a message box and saved to `%APPDATA%\ProjectCAD\crash.log`

## [0.3.0] - 2026-11-24

### Added
- Interface languages: English, Español, Français, Deutsch, Português, Italiano, Nederlands, Polski, Русский, Українська, Türkçe, 简体中文, 日本語 and 한국어 (Settings > General > Language); Chinese, Japanese and Korean use a font installed on the system
- A tutorial that opens at the first start, with Previous, Next and Skip; Help > Tutorial and Settings > General open it again
- Phase 8 batch B: construction lines (XLine) and rays with snapping along their whole length, and a parallel snap with a tracking line; project file format 29
- Phase 8 batch A: Move, Copy, Rotate..., Scale... and Mirror... tools driven by picked base, reference and target points, and a Stretch tool with a crossing window; all points snap and accept typed coordinates
- Settings window (File > Settings, Ctrl+Comma, or the Settings button): General, Interface, Navigation and Controls pages
- Rebindable keyboard shortcuts with conflict warnings, and control presets modelled on ProjectCAD, Blender, Godot and Roblox Studio (shortcuts and mouse navigation)
- Configurable mouse navigation: orbit, pan and drag-zoom gestures, speeds, inverted zoom and orbit, fly keys (W A S D Q E while the orbit button is held)
- Blender-style modal Grab / Rotate / Scale (G / R / S) with X / Y / Z axis lock, plane lock, typed values, Ctrl snapping, Enter/click to confirm and Esc/right-click to cancel
- Standard views (front, back, right, left, top, bottom, isometric), orthographic projection, focus on selection, and a clickable axis triad in the 3D view
- Smooth camera transitions for fit, focus and standard views; UI animation speed and UI scale settings
- Select all, deselect all, invert selection, arrow-key nudge, focus mode (hide panels), gizmo move/rotate modes
- File > Open recent, autosave to the settings folder, hover highlight in the 2D view, grid and frame-time toggles

### Changed
- On Windows the release build no longer opens a console window beside the app
- Sharper look: smaller corner radii, short shadows, accent-coloured hover outlines and no grow-on-hover (sizes and spacing unchanged)
- Menu entries show the shortcut currently bound to them
- Ctrl+D (duplicate) no longer runs while a text field has the keyboard

## [0.2.0] - 2026-11-23

### Added

#### Phase 2: leftovers and constraints
- Construction geometry; split, join, align and distribute; trim, split and intersection snap for ellipses and splines
- Constraints: point on line, point on circle, Symmetric button, constraint glyphs in the 2D view, pinned dragging; constraint values can be parameter expressions
- Groups and object metadata; associative linear dimensions; hatch patterns (lines, cross, solid)
- SVG import and PDF export

#### Phase 3: geometry and parametric modelling
- Sparse constraint solver (a 400-line chain takes 178 ms instead of 3.1 s)
- STEP export: faceted B-Reps, then analytic planes and cylinders with line, circle and ellipse edges
- 3D picking with a BVH, face and edge selection, section planes with caps, and a translate gizmo for Box, Cylinder and Sphere
- Face and edge references that survive rebuilds: sketches on faces follow the face, fillets and chamfers keep their edges
- Tapered extrude and smooth loft through three or more sections
- A rebuild stops when a newer request arrives; a panic in a feature is reported as that feature's error

#### Phase 4: architecture
- Levels, straight walls with automatic joins (L, T, X and hubs), plan outlines and wall solids
- Doors and windows hosted in walls, cut out of the wall solid
- Rooms with areas and perimeters, floors, roofs (flat, shed, gable, hip) and straight stairs
- Multi-floor plan views and "Apply to level"

#### Phase 5: mechanical parts and assemblies
- Part generators in the feature list: involute spur gears, stepped shafts, helical springs, ISO hex bolts and nuts (with optional modelled threads) and deep groove ball bearings
- Components, grounded components, joints (fixed, revolute, slider) with frames taken from faces, and the bill of materials with CSV export
- Exploded views with steps and trail lines
- Interference and clearance checks; dependency graph so a feature recomputes only when what it reads changes; draft of existing planar faces

#### Phase 6: advanced engineering
- Accuracy labels on every analysis result: exact, approximate or validated against a named case
- Mass properties of bodies and assemblies; joint limits; motion studies with a collision check and CSV export
- Closed-loop joints solved by Levenberg-Marquardt; dragging joints in the editor
- Tetrahedral mesher and static linear-elastic FEA with fixed faces, forces, pressures, gravity, a safety factor and a coloured result in 3D
- Validation report: fixed benchmark cases against analytic results (`docs/VALIDATION.md`)

#### Phase 7: optimisation and production
- Fast assemblies: components placed in parallel and reused while unchanged, instanced 3D drawing, a benchmark harness (`docs/BENCHMARKS.md`)
- Static studies, motion studies, interference checks and validation benchmarks run on a worker thread, with a progress line and "Cancel job"
- Exchange formats: glTF (`.glb`), 3MF and IFC4 export; STL and OBJ import as a mesh body; STEP export of cones and spheres
- Docked panels, light and dark themes with four accent colours, a settings file, command search (Ctrl+K), a rotate gizmo and gizmo drags of jointed components
- Plugin API: a Plugins menu, the MCP tool `apply_commands`, the `cad-plugin-api` crate with an example plugin, and `docs/PLUGINS.md`
- User guide (`docs/USER_GUIDE.md`) with screenshots made by `tests/mcp_docs_shots.sh`

### Changed
- Project file format 10 to 28; files from 0.1.0 still open
- The app runs analysis jobs on a worker thread instead of the UI thread
- CI runs `cargo clippy --workspace --all-targets -- -D warnings` before the tests
- README rewritten; `docs/DESIGN.md` and `docs/ROADMAP.md` updated for the whole roadmap

### Known limits
- What is not done is collected in "Beyond the roadmap" in [docs/ROADMAP.md](docs/ROADMAP.md); the accuracy labels and the benchmark cases are in [docs/VALIDATION.md](docs/VALIDATION.md).

## [0.1.0] - 2026-11-16

### Added
- Phase 1 core: workspace of `cad-geometry`, `cad-document`, `cad-renderer` and `cad-app`; shapes (line, circle, rectangle, box, cylinder, sphere); commands with atomic undo and redo; the `.cadproj` format; 2D and 3D viewports; selection, move, numeric edit and delete
- Phase 2 milestone 1: layers (colour, visibility, lock), snapping (endpoint, midpoint, centre, intersection), grid snap, Shift polar constraint, arcs and polylines, rotate, mirror, duplicate and scale
- Phase 2 milestone 2: trim, extend, offset, fillet and chamfer
- Phase 2 milestone 3: text and linear dimensions, units and decimals, SVG and DXF R12 export
- Phase 2 milestone 4: 15 constraint types on lines, circles and arcs with a Levenberg-Marquardt solver, degrees-of-freedom reporting and driving values
- Phase 2 milestone 5: layer line types and weights, ellipses, splines, polygons, perpendicular and tangent snap, typed coordinates, arrays
- Phase 2 milestone 6: hatch, leaders, radial and angular dimensions, DXF import with a skip report, benchmark baseline
- A first part of Phase 3: parameters with units and expressions, B-Rep kernel, extrude and revolve with booleans, feature history, sketches on planes and faces, fillet, chamfer, sweep, loft, shell, patterns, mirror, and STL and OBJ export
- MIT license, CI and release workflows

[0.4.0]: https://github.com/lucas-s-b/ProjectCAD/compare/v0.3.1...v0.4.0
[0.3.1]: https://github.com/lucas-s-b/ProjectCAD/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/lucas-s-b/ProjectCAD/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/lucas-s-b/ProjectCAD/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/lucas-s-b/ProjectCAD/releases/tag/v0.1.0
