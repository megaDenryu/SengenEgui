//! タブを足す候補の試験。既存の描画・入力の共通部を使い、文字の位置からボタンと候補を押す。

use super::docking::{メインの矩形, 試験のパネル, 試験の並べ方};
use sengen_egui::{ノード, パネルを並べる, 並べ方の変更, 文字表示};

#[derive(Clone, Debug)]
pub enum 応答 {
    変更(並べ方の変更<試験のパネル>),
    追加(試験のパネル),
}

pub fn 容器(
    並べ方: &試験の並べ方,
) -> sengen_egui::パネルを並べる型<応答, 試験のパネル> {
    パネルを並べる("候補の試験", 並べ方, 応答::変更)
        .パネルを置く(試験のパネル::甲, "A", 文字表示("甲の中身"))
        .パネルを置く(試験のパネル::乙, "B", 文字表示("乙の中身"))
        .パネルを置く(試験のパネル::丙, "C", 文字表示("丙の中身"))
}

pub fn 描く(
    本体: &egui::Context,
    出来事: Vec<egui::Event>,
    木を組む: &dyn Fn() -> ノード<応答>,
) -> (Vec<応答>, egui::FullOutput) {
    super::output::入力を指定して描画する(
        本体,
        egui::RawInput {
            screen_rect: Some(メインの矩形),
            events: 出来事,
            ..Default::default()
        },
        木を組む,
    )
}

pub fn クリックする(
    本体: &egui::Context,
    位置: egui::Pos2,
    木を組む: &dyn Fn() -> ノード<応答>,
) -> Vec<応答> {
    let mut 集まり = 描く(本体, vec![], 木を組む).0;
    for 押した in [true, false] {
        集まり.extend(
            描く(
                本体,
                vec![
                    egui::Event::PointerMoved(位置),
                    super::ボタンの出来事(位置, egui::PointerButton::Primary, 押した),
                ],
                木を組む,
            )
            .0,
        );
    }
    集まり
}

pub fn 文字の中心(出力: &egui::FullOutput, 文字列: &str) -> egui::Pos2 {
    let 文字 = super::glyph::文字の図形一覧(出力)
        .into_iter()
        .find(|文字| 文字.galley.text() == 文字列)
        .unwrap_or_else(|| panic!("文字が無い: {文字列}"));
    egui::Rect::from_min_size(文字.pos, 文字.galley.size()).center()
}
