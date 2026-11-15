//! パネルの並べ方。どのウインドウのどの枠にどのパネルを置くか、枠をどう分けるか、どのパネルをタブとして重ねるかを、
//! egui に依らないデータとして表し、操作を当てて新しい並べ方を返す計算を持つ。描く部品は `tree::container::docking` にある。
//! パネルは利用する側が決めた型の値で見分け、この層はパネルの種類を知らない。並べ方は serde で保存して読み戻せる。

mod apply;
#[cfg(test)]
mod apply_tests;
mod change;
#[cfg(test)]
mod change_tests;
pub(crate) mod drop_spot;
mod edge;
mod error;
mod frame;
mod invariant;
mod layout;
mod operation;
mod other_window;
mod other_window_list;
mod persist;
#[cfg(test)]
mod persist_tests;
mod place;
pub(crate) mod placed_border;
pub(crate) mod placement;
#[cfg(test)]
mod placement_tests;
mod split;
#[cfg(test)]
mod test_panels;
mod tree;
mod window;
mod window_display;
#[cfg(test)]
mod window_tests;
#[path = "ウインドウの識別子def.rs"]
mod ウインドウの識別子def;

pub use change::並べ方の変更;
pub use edge::枠の縁;
pub use error::{並べ方の生成Error, 操作の適用Error, 枠の生成Error};
pub use frame::枠;
pub use layout::パネルの並べ方;
pub use operation::{並べ方の操作, 分割の場所};
pub use other_window::メインでないウインドウ;
pub use place::パネルの置き先;
pub use split::{分割の向き, 枠の分割};
pub use tree::枠の木;
pub use window::ウインドウの位置と大きさ;
pub use window_display::ウインドウの出し方;
pub use ウインドウの識別子def::{ウインドウの番号, ウインドウの識別子};

/// パネルの識別子とは、利用する側がパネルを見分けるための値の型が満たす条件のことである。
/// 部品はドラッグの間の記憶を egui の一時記憶へ置き、スクロールの位置をパネルごとに分けるため、複製でき、ハッシュを取れ、
/// スレッドをまたいで渡せる必要がある。
pub trait パネルの識別子: Eq + std::hash::Hash + Clone + Send + Sync + 'static {}

impl<型: Eq + std::hash::Hash + Clone + Send + Sync + 'static> パネルの識別子 for 型 {}
