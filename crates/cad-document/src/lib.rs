mod analysis;
mod assembly;
pub mod document;
mod drafting;
mod features;
pub mod file;
pub mod history;
pub mod samples;
mod sheets;
pub mod units;

// The folders are private: each public module keeps its path at the crate root.
pub use analysis::{fea_mesh, mass, study, validation};
pub use assembly::{bom, component, joint, joint_loop, motion};
pub use drafting::{block, constraints, linetype, sketch};
pub use features::{feature, part, rebuild};
pub use sheets::{drawing, paper, sheet};

#[cfg(test)]
mod document_tests;

pub use cad_constraints::{Constraint, PointKind, PointRef, Solution, SolveError, Status};
pub use cad_modeler::{Body, BodyEdge, Bvh, BoolOp, Convexity, EdgeGeom, Plane3, Surface, ray_triangle};
pub use cad_params::{ParamError, ParamSet, Value};
pub use document::{Command, ConstraintId, DocError, Document, Entity, EntityId, FORMAT_VERSION, Layer, LayerId, NextIds};
pub use feature::{Axis3, BODY_TOLERANCE, BodyOp, EDGE_PICK_TOLERANCE, Feature, FeatureId, FeatureKind, MirrorSource, RevolveAxis, Target};
pub use history::History;
pub use joint::{ExplodeStep, Frame, Joint, JointId, JointKind};
pub use linetype::LineType;
pub use cad_mech::{Check, Clearance, MATERIALS, Material, Meeting, Overlap, Part};
pub use bom::{BomRow, bom_csv};
pub use block::{AttrDef, BlockDef, BlockId};
pub use drawing::{ModelView, ViewDir, ViewGeometry};
pub use paper::{Layout, LayoutId, TitleBlock, Viewport};
pub use sheet::{Cell, CellValue};
pub use cad_analysis::{Accuracy, FEA, FOUR_BAR, FeaResult, MAX_DOFS, MESHED, MassProps, MeshStats, SAMPLED, SOLVED, TET_FACES, TetMesh, four_bar_rocker};
pub use study::{Load, LoadKind, Study, StudyReport};
pub use validation::{Benchmark, CANTILEVER, CANTILEVER_SIZES, SOLID_BOX, SOLID_CYLINDER, TENSION_BAR, benchmarks, validation_markdown};
pub use fea_mesh::MeshReport;
pub use mass::{MassReport, MassRow};
pub use motion::{Collision, MAX_STEPS, Motion, MotionStudy};
pub use component::{Component, ComponentId, mm};
pub use part::{HoleType, PartDef};
pub use features::refs::{FaceKey, FaceRef, edge_keys};
pub use rebuild::{FeatureState, RebuildResult, Rebuilder, panic_message};
pub use sketch::{BasePlane, Level, PlaneDef, Sketch, SketchId, SketchPlanes};
pub use units::{Settings, Units};
