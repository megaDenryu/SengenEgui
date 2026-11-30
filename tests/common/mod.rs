//! テストの共通部。egui の入力を合成して木を描画し、発した応答を集める。
//! 木は毎フレーム組み直すため、木を組む関数を受け取ってフレームごとに呼ぶ。

#![allow(dead_code)]

pub mod accent;
pub mod docking;
pub mod docking_tree;
pub mod docking_viewport;
pub mod docking_viewport_input;
pub mod drag;
pub mod drawing_area;
pub mod drawing_area_shapes;
pub mod font_measure;
pub mod glyph;
pub mod icon;
pub mod image;
pub mod multiple_range_frames;
pub mod output;
pub mod overlay;
pub mod overlay_idle;
pub mod range_band;
pub mod range_frame;
pub mod ratio_place;
pub mod scene_view;
pub mod shapes;
pub mod time_rows;
pub mod time_rows_point;
#[path = "タブを足すtest準備.rs"]
pub mod タブを足すtest準備;
#[path = "文字の矩形test準備.rs"]
pub mod 文字の矩形test準備;
#[path = "時間の目盛りtest準備.rs"]
pub mod 時間の目盛りtest準備;
#[path = "部品の描き手test準備.rs"]
pub mod 部品の描き手test準備;

use sengen_egui::ノード;

/// 出来事を入れて1フレーム描画し、発した応答を返す。
pub fn 描画する<M: Clone>(
    eguiの本体: &egui::Context,
    出来事一覧: Vec<egui::Event>,
    木を組む: &dyn Fn() -> ノード<M>,
) -> Vec<M> {
    let mut 集まり = Vec::new();
    let 入力 = egui::RawInput {
        events: 出来事一覧,
        ..Default::default()
    };
    let _ = eguiの本体.run(入力, |eguiの本体| {
        egui::CentralPanel::default().show(eguiの本体, |ui| {
            集まり.extend(木を組む().描画して集める(ui));
        });
    });
    集まり
}

/// ポインタのボタンの出来事を作る。
pub fn ボタンの出来事(
    位置: egui::Pos2,
    ボタン: egui::PointerButton,
    押した: bool,
) -> egui::Event {
    egui::Event::PointerButton {
        pos: 位置,
        button: ボタン,
        pressed: 押した,
        modifiers: egui::Modifiers::default(),
    }
}

/// 位置へ移動し、ボタンを押して放す3フレームを回し、全フレームで発した応答を返す。
/// 最初のフレームは配置を決めるためだけに描画する（egui は前フレームの配置で当たりを判定する）。
pub fn クリックする<M: Clone>(
    eguiの本体: &egui::Context,
    位置: egui::Pos2,
    ボタン: egui::PointerButton,
    木を組む: &dyn Fn() -> ノード<M>,
) -> Vec<M> {
    let mut 集まり = 描画する(eguiの本体, vec![], 木を組む);
    集まり.extend(描画する(
        eguiの本体,
        vec![
            egui::Event::PointerMoved(位置),
            ボタンの出来事(位置, ボタン, true),
        ],
        木を組む,
    ));
    集まり.extend(描画する(
        eguiの本体,
        vec![ボタンの出来事(位置, ボタン, false)],
        木を組む,
    ));
    集まり
}

/// 左クリックの3フレームを回し、発した応答を返す。
pub fn 左クリックする<M: Clone>(
    eguiの本体: &egui::Context,
    位置: egui::Pos2,
    木を組む: &dyn Fn() -> ノード<M>,
) -> Vec<M> {
    クリックする(eguiの本体, 位置, egui::PointerButton::Primary, 木を組む)
}

/// キーの押下の出来事を作る。
pub fn キー押下(キー: egui::Key, 修飾キー: egui::Modifiers) -> egui::Event {
    egui::Event::Key {
        key: キー,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: 修飾キー,
    }
}

/// 文字入力の出来事を作る。
pub fn 文字入力(文字: &str) -> egui::Event {
    egui::Event::Text(文字.to_string())
}
