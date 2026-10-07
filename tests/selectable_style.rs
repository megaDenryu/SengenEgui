//! 選択ボタンが装飾の文字の大きさとボタンの内余白を受け、選んでいる間の装飾（選択中の枠線）を選ばれている間だけ重ねることを確かめる。

mod common;

use common::output::入力を指定して描画する;
use sengen_egui::{スタイル, ノード, 枠線の色, 画素, 画素の組, 選択ボタン};

const 小さい文字と広い余白: スタイル = スタイル {
    文字サイズ: Some(画素(11.0)),
    ボタンの内余白: Some(画素の組(10.0, 5.0)),
    ..スタイル::無指定
};

const 選択中の枠線: スタイル = スタイル {
    枠線色: Some(枠線の色::テーマの選択の縁の色),
    枠線太さ: Some(画素(2.0)),
    ..スタイル::無指定
};

fn 図形を平らに並べる<'図形>(
    図形: &'図形 egui::Shape,
    集まり: &mut Vec<&'図形 egui::Shape>,
) {
    match 図形 {
        egui::Shape::Vec(図形一覧) => 図形一覧
            .iter()
            .for_each(|中| 図形を平らに並べる(中, 集まり)),
        _ => 集まり.push(図形),
    }
}

/// 選択ボタンを1つ描き、描いた図形と、その時点の見た目を返す。
fn 描く(選ばれている: bool, 装飾: スタイル) -> (Vec<egui::Shape>, egui::Visuals) {
    let eguiの本体 = egui::Context::default();
    let 木を組む = move || -> ノード<()> {
        選択ボタン("造成", 選ばれている, ())
            .装飾(装飾)
            .選んでいる間の装飾(選択中の枠線)
            .into()
    };
    let (_, 出力) =
        入力を指定して描画する(&eguiの本体, egui::RawInput::default(), &木を組む);
    let mut 集まり = Vec::new();
    出力
        .shapes
        .iter()
        .for_each(|切り抜いた図形| 図形を平らに並べる(&切り抜いた図形.shape, &mut 集まり));
    (
        集まり.into_iter().cloned().collect(),
        eguiの本体.style().visuals.clone(),
    )
}

fn 文字の大きさ(図形一覧: &[egui::Shape]) -> Option<f32> {
    図形一覧.iter().find_map(|図形| match 図形 {
        egui::Shape::Text(文字) if 文字.galley.text() == "造成" => 文字
            .galley
            .job
            .sections
            .first()
            .map(|区切り| 区切り.format.font_id.size),
        _ => None,
    })
}

/// 選ばれた面（選択の地の色で塗った矩形）の矩形。
fn 選ばれた面(図形一覧: &[egui::Shape], 見た目: &egui::Visuals) -> Option<egui::Rect> {
    図形一覧.iter().find_map(|図形| match 図形 {
        egui::Shape::Rect(矩形) if 矩形.fill == 見た目.selection.bg_fill => Some(矩形.rect),
        _ => None,
    })
}

fn 選択の縁の色の枠線があるか(
    図形一覧: &[egui::Shape],
    見た目: &egui::Visuals,
) -> bool {
    図形一覧.iter().any(|図形| match 図形 {
        egui::Shape::Rect(矩形) => {
            矩形.stroke.color == 見た目.selection.stroke.color && 矩形.stroke.width == 2.0
        }
        _ => false,
    })
}

#[test]
fn 装飾の文字の大きさで文字を描く() {
    let (図形一覧, _) = 描く(true, 小さい文字と広い余白);
    assert_eq!(文字の大きさ(&図形一覧), Some(11.0));
}

#[test]
fn 装飾のボタンの内余白で面を広げる() {
    let 狭い余白 = スタイル {
        ボタンの内余白: Some(画素の組(2.0, 5.0)),
        ..小さい文字と広い余白
    };
    let (広い図形, 見た目) = 描く(true, 小さい文字と広い余白);
    let (狭い図形, _) = 描く(true, 狭い余白);
    let 幅の差 = 選ばれた面(&広い図形, &見た目)
        .zip(選ばれた面(&狭い図形, &見た目))
        .map(|(広い, 狭い)| 広い.width() - 狭い.width());
    assert_eq!(幅の差, Some(16.0));
}

#[test]
fn 選んでいる間の装飾の枠線は選ばれている間だけ引く() {
    let (選ばれた図形, 見た目) = 描く(true, 小さい文字と広い余白);
    assert!(選択の縁の色の枠線があるか(
        &選ばれた図形,
        &見た目
    ));
    let (選ばれていない図形, 見た目) = 描く(false, 小さい文字と広い余白);
    assert!(!選択の縁の色の枠線があるか(
        &選ばれていない図形,
        &見た目
    ));
}
