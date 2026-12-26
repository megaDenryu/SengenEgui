//! 部品の描き手の差し替え。部品の地と輪郭を、利用する側が差し替えた描き手に描かせる。
//! 描き手を当てていない部品は、egui が今までどおりに描く。
//! 描き手のトレイト（型が持つべきメソッドの取り決め）と、描き手へ渡す材料の型と、描き手を当てる関数は公開する。
//! 部品に印を付けると、印の値から描き手を答える `印ごとの描き手` を、範囲を決めて当てられる。
//! 描き手を当てる手順（場所を取る・図形を入れる・地と枠を消す）は、部品がクレートの中で使う。

#[path = "ダイアログの描き手def.rs"]
mod ダイアログの描き手def;
#[path = "テキスト入力の縦の材料def.rs"]
mod テキスト入力の縦の材料def;
#[path = "ボタンの寸法def.rs"]
mod ボタンの寸法def;
#[path = "ボタンの縦の寸法def.rs"]
mod ボタンの縦の寸法def;
#[path = "内余白の問い先def.rs"]
mod 内余白の問い先def;
#[path = "印ごとの描き手def.rs"]
mod 印ごとの描き手def;
#[path = "印の参照先の表def.rs"]
mod 印の参照先の表def;
#[path = "印の描き手の検索error.rs"]
mod 印の描き手の検索error;
#[path = "取った場所def.rs"]
mod 取った場所def;
#[path = "図形の場所def.rs"]
mod 図形の場所def;
#[path = "固定中の見た目の状態def.rs"]
mod 固定中の見た目の状態def;
#[path = "指定された面def.rs"]
mod 指定された面def;
#[path = "描き手へ渡す印def.rs"]
mod 描き手へ渡す印def;
#[path = "描かれた文字def.rs"]
mod 描かれた文字def;
#[path = "群の項目def.rs"]
mod 群の項目def;
#[path = "行のボタンの高さ.rs"]
mod 行のボタンの高さ;
#[path = "見た目の表を固定中の状態へ入れ替え直す.rs"]
mod 見た目の表を固定中の状態へ入れ替え直す;
#[path = "見出しの行の矩形def.rs"]
mod 見出しの行の矩形def;
#[path = "適用中の描き手def.rs"]
mod 適用中の描き手def;
#[path = "部品の描き手def.rs"]
mod 部品の描き手def;
#[path = "部品の状態def.rs"]
mod 部品の状態def;
#[path = "部品の種類def.rs"]
mod 部品の種類def;
#[path = "部品の置き方def.rs"]
mod 部品の置き方def;
#[path = "部品の見た目の状態def.rs"]
mod 部品の見た目の状態def;
#[path = "部品を描く材料def.rs"]
mod 部品を描く材料def;
#[path = "面を消す.rs"]
mod 面を消す;

pub(crate) use ダイアログの描き手def::ダイアログの描き手;
pub(crate) use テキスト入力の縦の材料def::テキスト入力の縦の材料;
pub use 印ごとの描き手def::印ごとの描き手;
pub(crate) use 印の参照先の表def::{
    印の参照先の置き換え, 印の参照先の表, 印の型ごとの参照先
};
pub(crate) use 印の描き手の検索error::印の描き手の検索Error;
pub(crate) use 取った場所def::取った場所;
pub(crate) use 図形の場所def::図形の場所;
pub(crate) use 固定中の見た目の状態def::{
    固定中の状態の一時切り替え, 固定中の見た目の状態,
};
pub use 指定された面def::指定された面;
pub(crate) use 描き手へ渡す印def::描き手へ渡す印;
pub(crate) use 描かれた文字def::描かれた文字;
pub use 群の項目def::群の項目;
pub(crate) use 行のボタンの高さ::calc行のボタンの高さ;
pub(crate) use 見た目の表を固定中の状態へ入れ替え直す::見た目の表を固定中の状態へ入れ替え直す;
pub(crate) use 見出しの行の矩形def::見出しの行の矩形;
pub(crate) use 適用中の描き手def::{描き手の置き換え, 適用中の描き手};
pub use 適用中の描き手def::{
    部品の描き手を外す, 部品の描き手を適用する
};
pub use 部品の描き手def::部品の描き手;
pub use 部品の状態def::部品の状態;
pub use 部品の種類def::部品の種類;
pub(crate) use 部品の置き方def::部品の置き方;
pub use 部品の見た目の状態def::部品の見た目の状態Kind;
pub use 部品を描く材料def::部品を描く材料;
pub(crate) use 面を消す::{
    任せるボタンの見た目にする, 見た目を変えて描く, 選ばれている間の面を消す, 部品の面を消す,
};
