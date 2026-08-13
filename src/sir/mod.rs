pub type BlockId = String;
pub mod module;
pub mod function;
pub mod block;
pub mod instruction;
pub mod value;
pub mod builder;
pub mod printer;

pub use module::*;
pub use function::*;
pub use block::*;
pub use instruction::*;
pub use value::*;
pub use builder::*;
pub use printer::*;
