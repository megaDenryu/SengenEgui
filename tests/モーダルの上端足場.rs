//! 足場テスト。モーダルの枠の上端が、開いているあいだ中身の高さを変えても動かないことと、開き直しと画面の大きさの変化で中央へ戻ることをテストする。

mod common;

use common::output::入力を指定して描画する;
use common::部品の描き手test準備::描き手を適用した本体;
use sengen_egui::{ノード, モーダル, 文字表示, 画素};

const 画面の大きさ: egui::Vec2 = egui::vec2(400.0, 600.0);
const 端との間: f32 = 16.0;

fn 木(行数: usize, 開いている: bool) -> ノード<()> {
    let 行list: Vec<ノード<()>> = (0..行数)
        .map(|番号| 文字表示(format!("{番号}行目")).into())
        .collect();
    モーダル("上端の足場", 開いている, 行list)
        .画面に収める(画素(端との間))
        .into()
}

fn 描く(
    eguiの本体: &egui::Context,
    画面: egui::Vec2,
    出来事list: Vec<egui::Event>,
    行数: usize,
    開いている: bool,
) -> egui::FullOutput {
    let 入力 = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, 画面)),
        events: 出来事list,
        ..Default::default()
    };
    入力を指定して描画する(eguiの本体, 入力, &|| 木(行数, 開いている)).1
}

fn 枠の矩形(eguiの本体: &egui::Context) -> egui::Rect {
    eguiの本体
        .memory(|記憶| 記憶.area_rect(egui::Id::new("上端の足場")))
        .unwrap_or_else(|| panic!("モーダルの枠の範囲を記憶していない"))
}

/// 淡く現れる間を過ぎるまで描き、枠の矩形を返す。
fn 落ち着くまで描く(eguiの本体: &egui::Context, 画面: egui::Vec2, 行数: usize) -> egui::Rect {
    for _ in 0..10 {
        描く(eguiの本体, 画面, Vec::new(), 行数, true);
    }
    枠の矩形(eguiの本体)
}

fn 同じ位置か(左: f32, 右: f32) -> bool {
    (左 - 右).abs() < 0.5
}

#[test]
fn 開いたときは置ける領域の中央に置く() {
    let 枠 = 落ち着くまで描く(&egui::Context::default(), 画面の大きさ, 10);
    assert!((枠.center().y - 300.0).abs() < 1.0, "{枠:?}");
    assert!((枠.center().x - 200.0).abs() < 1.0, "{枠:?}");
}

#[test]
fn 開いているあいだに中身が縮んでも伸びても上端は動かない() {
    let eguiの本体 = egui::Context::default();
    let 初め = 落ち着くまで描く(&eguiの本体, 画面の大きさ, 10);
    描く(&eguiの本体, 画面の大きさ, Vec::new(), 3, true);
    let 縮んだ直後 = 枠の矩形(&eguiの本体);
    let 伸びた後 = 落ち着くまで描く(&eguiの本体, 画面の大きさ, 15);
    assert!(縮んだ直後.height() < 初め.height(), "{縮んだ直後:?} {初め:?}");
    assert!(同じ位置か(縮んだ直後.top(), 初め.top()), "{縮んだ直後:?} {初め:?}");
    assert!(伸びた後.height() > 初め.height(), "{伸びた後:?} {初め:?}");
    assert!(同じ位置か(伸びた後.top(), 初め.top()), "{伸びた後:?} {初め:?}");
}

#[test]
fn 入力のある回に中身が縮んでもその回の上端は動かない() {
    let eguiの本体 = egui::Context::default();
    let 初め = 落ち着くまで描く(&eguiの本体, 画面の大きさ, 10);
    let 動かした = egui::Event::PointerMoved(egui::pos2(1.0, 1.0));
    描く(&eguiの本体, 画面の大きさ, vec![動かした], 3, true);
    let 枠 = 枠の矩形(&eguiの本体);
    assert!(同じ位置か(枠.top(), 初め.top()), "{枠:?} {初め:?}");
}

#[test]
fn 下端を超える分だけ上端を上げ縮んでも下げない() {
    let eguiの本体 = egui::Context::default();
    let 初め = 落ち着くまで描く(&eguiの本体, 画面の大きさ, 3);
    let 伸びた後 = 落ち着くまで描く(&eguiの本体, 画面の大きさ, 25);
    let 縮んだ後 = 落ち着くまで描く(&eguiの本体, 画面の大きさ, 3);
    let 入りきらない = 落ち着くまで描く(&eguiの本体, 画面の大きさ, 100);
    assert!(伸びた後.top() < 初め.top(), "{伸びた後:?} {初め:?}");
    assert!(
        同じ位置か(伸びた後.bottom(), 画面の大きさ.y - 端との間),
        "{伸びた後:?}"
    );
    assert!(同じ位置か(縮んだ後.top(), 伸びた後.top()), "{縮んだ後:?}");
    assert!(
        入りきらない.top() >= 端との間 - 0.5
            && 入りきらない.bottom() <= 画面の大きさ.y - 端との間 + 0.5,
        "{入りきらない:?}"
    );
}

#[test]
fn 閉じて開き直すと中央から始まる() {
    let eguiの本体 = egui::Context::default();
    落ち着くまで描く(&eguiの本体, 画面の大きさ, 10);
    落ち着くまで描く(&eguiの本体, 画面の大きさ, 3);
    描く(&eguiの本体, 画面の大きさ, Vec::new(), 3, false);
    let 枠 = 落ち着くまで描く(&eguiの本体, 画面の大きさ, 3);
    assert!((枠.center().y - 300.0).abs() < 1.0, "{枠:?}");
}

#[test]
fn 画面の大きさが変わると中央から置き直す() {
    let eguiの本体 = egui::Context::default();
    落ち着くまで描く(&eguiの本体, 画面の大きさ, 10);
    落ち着くまで描く(&eguiの本体, 画面の大きさ, 3);
    let 枠 = 落ち着くまで描く(&eguiの本体, egui::vec2(400.0, 800.0), 3);
    assert!((枠.center().y - 400.0).abs() < 1.0, "{枠:?}");
}

#[test]
fn 大きさが落ち着いたら描き直しを求め続けない() {
    let eguiの本体 = egui::Context::default();
    落ち着くまで描く(&eguiの本体, 画面の大きさ, 3);
    落ち着くまで描く(&eguiの本体, 画面の大きさ, 25);
    let 出力 = 描く(&eguiの本体, 画面の大きさ, Vec::new(), 25, true);
    assert!(
        出力.platform_output.request_discard_reasons.is_empty(),
        "{:?}",
        出力.platform_output.request_discard_reasons
    );
    assert_eq!(出力.platform_output.num_completed_passes, 1);
    let 次を描くまで = 出力
        .viewport_output
        .get(&egui::ViewportId::ROOT)
        .map(|出力| 出力.repaint_delay);
    assert_eq!(次を描くまで, Some(std::time::Duration::MAX));
}

#[test]
fn 部品の描き手が当たっていても上端は動かない() {
    let eguiの本体 = 描き手を適用した本体();
    let 初め = 落ち着くまで描く(&eguiの本体, 画面の大きさ, 10);
    let 縮んだ後 = 落ち着くまで描く(&eguiの本体, 画面の大きさ, 3);
    assert!((初め.center().y - 300.0).abs() < 1.0, "{初め:?}");
    assert!(同じ位置か(縮んだ後.top(), 初め.top()), "{縮んだ後:?} {初め:?}");
}
