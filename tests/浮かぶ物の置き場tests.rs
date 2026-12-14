//! 浮かぶ物を置ける領域(固定したパネルを除いた、浮かぶ物を置いてよい範囲)の右下の近くで開いた右クリックのメニューが、領域の内側に置かれることをテストする。
//! 参照: Blitzdrache0 の issue #633(根3)の契約5。
//! 観測するのは、描いた文字(メニューの項目)の矩形だけである。

use sengen_egui::{ノード, ボタン, 付け足せる, 子, 縦積み};

const 画面の幅: f32 = 800.0;
const 画面の高さ: f32 = 600.0;
const 左のパネルの幅: f32 = 200.0;
const 上のパネルの高さ: f32 = 40.0;
const 下のパネルの高さ: f32 = 40.0;
const メニューを開く前に描くフレーム数: usize = 1;
const メニューの大きさが決まるまで描くフレーム数: usize = 4;

// 浮かぶ物を置ける領域の矩形。上と下と左のパネルを除いた、画面の残りである。
fn 浮かぶ物を置ける領域の矩形() -> egui::Rect {
    egui::Rect::from_min_max(
        egui::pos2(左のパネルの幅, 上のパネルの高さ),
        egui::pos2(画面の幅, 画面の高さ - 下のパネルの高さ),
    )
}

// 領域の右下の隅に置く、右クリックのメニューを付けたボタン。
fn 右下の隅に置く領域() -> egui::Rect {
    egui::Rect::from_min_max(
        egui::pos2(画面の幅 - 100.0, 画面の高さ - 下のパネルの高さ - 40.0),
        egui::pos2(画面の幅, 画面の高さ - 下のパネルの高さ),
    )
}

fn 右クリックメニュー付きのボタン() -> ノード<()> {
    縦積み(子![
        ボタン("押す", ()).右クリックメニュー(子![ボタン("消す", ())])
    ])
    .into()
}

// 上と下と左のパネルを描いた後、中央のパネルの中の右下の隅へ、木を描いて1フレーム進める。
fn 一回描く(
    eguiの本体: &egui::Context, 出来事一覧: Vec<egui::Event>
) -> egui::FullOutput {
    let 入力 = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(画面の幅, 画面の高さ),
        )),
        events: 出来事一覧,
        ..Default::default()
    };
    eguiの本体.run(入力, |eguiの本体| {
        egui::TopBottomPanel::top("上のパネル")
            .exact_height(上のパネルの高さ)
            .show(eguiの本体, |_| {});
        egui::TopBottomPanel::bottom("下のパネル")
            .exact_height(下のパネルの高さ)
            .show(eguiの本体, |_| {});
        egui::SidePanel::left("左のパネル")
            .exact_width(左のパネルの幅)
            .show(eguiの本体, |_| {});
        egui::CentralPanel::default().show(eguiの本体, |ui| {
            let 隅 = egui::UiBuilder::new().max_rect(右下の隅に置く領域());
            ui.scope_builder(隅, |内側| {
                let _ = 右クリックメニュー付きのボタン().描画して集める(内側);
            });
        });
    })
}

fn 指定の文字を描いた矩形(図形: &egui::Shape, 文字列: &str) -> Option<egui::Rect> {
    match 図形 {
        egui::Shape::Text(文字の図形) if 文字の図形.galley.text() == 文字列 => {
            Some(文字の図形.visual_bounding_rect())
        }
        egui::Shape::Vec(図形一覧) => 図形一覧
            .iter()
            .find_map(|中| 指定の文字を描いた矩形(中, 文字列)),
        _ => None,
    }
}

fn 文字の矩形(出力: &egui::FullOutput, 文字列: &str) -> Option<egui::Rect> {
    出力
        .shapes
        .iter()
        .find_map(|切り抜いた図形| 指定の文字を描いた矩形(&切り抜いた図形.shape, 文字列))
}

#[test]
fn 浮かぶ物を置ける領域の右下の近くで開いた右クリックのメニューは領域の内側に置かれる() {
    let eguiの本体 = egui::Context::default();
    // ボタンは隅の左上に置かれるので、右クリックの位置は隅の左上の少し内側(ボタンの上)にする。
    let 位置 = 右下の隅に置く領域().min + egui::vec2(10.0, 10.0);
    for _ in 0..メニューを開く前に描くフレーム数 {
        let _ = 一回描く(&eguiの本体, vec![]);
    }
    let _ = 一回描く(
        &eguiの本体,
        vec![
            egui::Event::PointerMoved(位置),
            egui::Event::PointerButton {
                pos: 位置,
                button: egui::PointerButton::Secondary,
                pressed: true,
                modifiers: egui::Modifiers::default(),
            },
        ],
    );
    let mut 最後の出力 = 一回描く(
        &eguiの本体,
        vec![egui::Event::PointerButton {
            pos: 位置,
            button: egui::PointerButton::Secondary,
            pressed: false,
            modifiers: egui::Modifiers::default(),
        }],
    );
    for _ in 0..メニューの大きさが決まるまで描くフレーム数 {
        最後の出力 = 一回描く(&eguiの本体, vec![]);
    }
    let Some(項目) = 文字の矩形(&最後の出力, "消す") else {
        panic!("メニューの項目「消す」が描かれていない");
    };
    assert!(
        浮かぶ物を置ける領域の矩形().contains_rect(項目),
        "項目 {項目:?} が領域 {:?} の外にある",
        浮かぶ物を置ける領域の矩形()
    );
}
