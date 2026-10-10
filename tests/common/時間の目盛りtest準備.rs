//! 時間の目盛りの試験の準備。秒の文字を描く時間の目盛りを置いた木を組み、描いた文字を読み、規則どおりなら描く文字の並びを
//! 試験の側で求める。全体の範囲 0〜100 を幅（論理画素）へ写す。

use super::glyph::文字の図形一覧;
use super::time_rows::{空の部品, 試験の応答};
use sengen_egui::{ノード, 帯の値の差, 時間の目盛り, 時間の行, 画素};

pub fn 差(数: f64) -> 帯の値の差 {
    帯の値の差::倍精度の小数から生成する(数)
}

pub fn 秒の目盛り(候補: &[f64]) -> 時間の目盛り {
    match 時間の目盛り::生成する(候補.iter().map(|数| 差(*数)), |値| {
        format!("{}秒", 値.倍精度の小数にする())
    }) {
        Ok(目盛り) => 目盛り,
        Err(不正) => panic!("試験の刻みの候補は正しい（到達したらバグ）: {不正}"),
    }
}

pub fn 目盛りの木(
    候補: &'static [f64], 幅: f32
) -> impl Fn() -> ノード<試験の応答> {
    move || {
        空の部品()
            .幅(画素(幅))
            .行を置く(時間の行())
            .時間の目盛りを描く(秒の目盛り(候補))
            .位置の線を動かしたら発する(試験の応答::位置の線)
            .into()
    }
}

/// 2フレーム描き、描いた文字を左から順に、文字と描いた矩形の組で返す。
pub fn 描いた文字(
    木を組む: &dyn Fn() -> ノード<試験の応答>
) -> Vec<(String, egui::Rect)> {
    let eguiの本体 = egui::Context::default();
    let _ = super::output::入力を指定して描画する(
        &eguiの本体,
        egui::RawInput::default(),
        木を組む,
    );
    let (_, 出力) = super::output::入力を指定して描画する(
        &eguiの本体,
        egui::RawInput::default(),
        木を組む,
    );
    let mut 一覧: Vec<(String, egui::Rect)> = 文字の図形一覧(&出力)
        .into_iter()
        .map(|図形| (図形.galley.text().to_string(), 図形.visual_bounding_rect()))
        .collect();
    一覧.sort_by(|甲, 乙| 甲.1.left().total_cmp(&乙.1.left()));
    一覧
}

/// 試験の側で、部品と同じ字（テーマの小さい字）で並べた文字の幅を測る。
pub fn 文字の幅(文字列: &str) -> f64 {
    let eguiの本体 = egui::Context::default();
    let _ = eguiの本体.run(egui::RawInput::default(), |_| {});
    let 字 = egui::TextStyle::Small.resolve(&eguiの本体.style());
    eguiの本体
        .fonts(|フォント| {
            フォント
                .layout_no_wrap(文字列.to_string(), 字, egui::Color32::WHITE)
                .size()
                .x
        })
        .into()
}

/// 全体の範囲 0〜100 を幅（論理画素）へ写したとき、規則どおりなら描く文字の並び。刻みは、始めと終わりの文字の広い方に
/// 線と文字の空き3と文字の間の空き12を足した間隔以上になる最も小さい刻みの並びの要素であり、軸の右の端を越える文字は描かない。
pub fn 規則どおりの文字(刻みの並び: &[f64], 幅: f64) -> Vec<String> {
    let 一の値の幅 = 幅 / 100.0;
    let 必要な間隔 = 文字の幅("0秒").max(文字の幅("100秒")) + 3.0 + 12.0;
    let Some(刻み) = 刻みの並び
        .iter()
        .find(|刻み| **刻み * 一の値の幅 >= 必要な間隔)
    else {
        panic!("試験の刻みの並びに足りる刻みがある");
    };
    (0..)
        .map(|番号| f64::from(番号) * 刻み)
        .take_while(|値| *値 <= 100.0)
        .map(|値| format!("{値}秒"))
        .filter(|文字列| {
            let 値: f64 = 文字列.trim_end_matches('秒').parse().unwrap_or(0.0);
            値 * 一の値の幅 + 3.0 + 文字の幅(文字列) <= 幅
        })
        .collect()
}

pub fn 文字列の並び(文字: &[(String, egui::Rect)]) -> Vec<String> {
    文字.iter().map(|(文字列, _)| 文字列.clone()).collect()
}
