//! パネルの並べ方の試験が使うパネルと、よく使う木の作り方。

use super::{パネルの並べ方, 分割の向き, 枠の木};
use crate::measure::割合;

/// 試験のパネルとは、試験で枠へ置くパネルを見分ける値のことである。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub(super) enum 試験のパネル {
    甲,
    乙,
    丙,
    丁,
}

pub(super) type 試験の結果 = Result<(), Box<dyn std::error::Error>>;

/// タブの並びの枠1つだけの木。
pub(super) fn 枠(
    タブ: &[試験のパネル],
) -> Result<枠の木<試験のパネル>, Box<dyn std::error::Error>> {
    Ok(枠の木::try_fromタブ(タブ.to_vec())?)
}

/// 2つの木を、向きと前の比率で並べた木。
pub(super) fn 分割(
    向き: 分割の向き,
    前の比率: f32,
    前: 枠の木<試験のパネル>,
    後: 枠の木<試験のパネル>,
) -> Result<枠の木<試験のパネル>, Box<dyn std::error::Error>> {
    Ok(枠の木::from分割(
        向き,
        割合::生成する(前の比率)?,
        前,
        後,
    ))
}

/// メインのウインドウの木から作った並べ方。
pub(super) fn 並べ方(
    木: 枠の木<試験のパネル>,
) -> Result<パネルの並べ方<試験のパネル>, Box<dyn std::error::Error>> {
    Ok(パネルの並べ方::try_fromメインのウインドウの木(木)?)
}
