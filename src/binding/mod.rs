pub mod index_meta;
pub mod coerce;
pub mod mapper;
pub mod precheck;
pub mod registry;
pub mod types;

pub use mapper::{decode_column, decode_row, encode_row};
pub use precheck::{evaluate_change, PreDeployReport, SchemaChange};
pub use registry::BindingRegistry;
pub use types::{BindingError, ColumnDef, ColumnType, Result, TableBinding};
