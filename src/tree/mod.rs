//! ノード木の中核。ノードは1フレーム分のUI記述であり、毎フレーム組み直して捨てる。
//! 操作は応答型 M の値として発行した応答へ積み、描画後に利用側がまとめて状態へ適用する。
//!
//! 部品は族（同じ種類の部品のグループ）ごとのモジュールに置く。族のモジュールは
//! 族の列挙と、その `描画する`・`写す`・`From` を持つ。部品を1つ足すときに触るのは
//! 部品自身のファイル・族のファイル・糖衣ファクトリの族のファイルの3つである。
//! 部品の多い入力の族と容器の族は、`写す` を族の中の map.rs に分けて置く。

/// 部品の型から族の列挙への `From` と、族の列挙を経て [`ノード`] へ変換する `From` を生やす。
/// 部品の型と族の選択肢の対応を1行で書き、その対応を族の列挙への変換だけに持たせる（ノードへの変換は族の列挙への変換を通る）。
/// 族のファイルで部品ごとに1行書く。応答型 M を持つ族は族の名前に `<M>` を付けて書き、応答型を持たない族は付けずに書く。
macro_rules! ノードへ変換する {
    ($族の選択肢:ident, $族:ident < $M:ident > :: $選択肢:ident, $部品:ty) => {
        impl<$M> From<$部品> for $族<$M> {
            fn from(値: $部品) -> Self {
                $族::$選択肢(値)
            }
        }

        impl<$M> From<$部品> for $crate::tree::ノード<$M> {
            fn from(値: $部品) -> Self {
                Self::$族の選択肢(<$族<$M> as From<$部品>>::from(値))
            }
        }
    };
    ($族の選択肢:ident, $族:ident :: $選択肢:ident, $部品:ty) => {
        impl From<$部品> for $族 {
            fn from(値: $部品) -> Self {
                $族::$選択肢(値)
            }
        }

        impl<M> From<$部品> for $crate::tree::ノード<M> {
            fn from(値: $部品) -> Self {
                Self::$族の選択肢(<$族 as From<$部品>>::from(値))
            }
        }
    };
}

pub mod attach;
pub mod container;
pub mod display;
pub mod input;
pub mod invisible;
mod map;
mod node;
pub(crate) mod typing_parts;
#[path = "アイコンの寸法の計測def.rs"]
mod アイコンの寸法の計測def;
#[path = "ノードを見積もる.rs"]
mod ノードを見積もる;
#[path = "余白と区切り線の長さ.rs"]
mod 余白と区切り線の長さ;
#[path = "入りきらない子の扱いkind.rs"]
mod 入りきらない子の扱いkind;
#[path = "入れ物の薄めdef.rs"]
pub(crate) mod 入れ物の薄めdef;
#[path = "区画の測り方list.rs"]
pub(crate) mod 区画の測り方list;
#[path = "大きさを見積もる材料def.rs"]
mod 大きさを見積もる材料def;
#[path = "描き手への問いdef.rs"]
mod 描き手への問いdef;
#[path = "操作の途中を分ける鍵def.rs"]
mod 操作の途中を分ける鍵def;
#[path = "文字の折り返し方kind.rs"]
mod 文字の折り返し方kind;
#[path = "文字の計測def.rs"]
mod 文字の計測def;
#[path = "読み上げの名前def.rs"]
pub(crate) mod 読み上げの名前def;

pub use node::ノード;
pub use 入りきらない子の扱いkind::入りきらない子の扱いKind;
pub use 大きさを見積もる材料def::大きさを見積もる材料;
pub use 文字の折り返し方kind::文字の折り返し方Kind;

/// 子ノード列を順に描画する。各容器の `描画する` が使う共通部。
pub(crate) fn 子を順に描画する<M: Clone>(
    子一覧: &[ノード<M>],
    ui: &mut egui::Ui,
    発行した応答: &mut Vec<M>,
) {
    for 子 in 子一覧 {
        子.描画する(ui, 発行した応答);
    }
}
