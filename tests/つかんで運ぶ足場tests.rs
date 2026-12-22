//! 足場テスト。確かめ終えたら消す。
//! つかんで運べるようにした行が、クリックを残し、背後のスクロール領域へドラッグを渡さないことを確かめる。

mod common;

use std::cell::RefCell;

use sengen_egui::{
    ノード, ボタン, 付け足せる, 縦スクロール, 部品の矩形の記録
};

#[derive(Clone, PartialEq, Debug)]
enum 応答 {
    押した,
}

const 行の数: u32 = 100;
const 測る行: u32 = 3;
const 外の遠い点: egui::Pos2 = egui::pos2(-1_000_000.0, -1_000_000.0);

fn 画面の矩形() -> egui::Rect {
    egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(300.0, 200.0))
}

fn 行の一覧の木(記録: &部品の矩形の記録) -> ノード<応答> {
    let 行list = (0..行の数)
        .map(|番号| {
            let 行 = ボタン(format!("行{番号}"), 応答::押した)
                .つかんで運べるようにする(番号);
            if 番号 == 測る行 {
                行.矩形を記録する(記録)
            } else {
                行
            }
        })
        .collect();
    縦スクロール("足場の一覧", 行list).into()
}

struct 一覧 {
    本体: egui::Context,
    記録: RefCell<部品の矩形の記録>,
}

impl 一覧 {
    fn new() -> Self {
        Self {
            本体: egui::Context::default(),
            記録: RefCell::new(部品の矩形の記録::default()),
        }
    }

    fn 一フレーム(&self, 出来事: Vec<egui::Event>) -> Vec<応答> {
        let 記録 = 部品の矩形の記録::default();
        *self.記録.borrow_mut() = 記録.clone();
        let mut 集まり = Vec::new();
        let 入力 = egui::RawInput {
            screen_rect: Some(画面の矩形()),
            events: 出来事,
            ..Default::default()
        };
        let _ = self.本体.run(入力, |本体| {
            egui::CentralPanel::default().show(本体, |ui| {
                集まり.extend(行の一覧の木(&記録).描画して集める(ui));
            });
        });
        集まり
    }

    fn 測る行の矩形(&self) -> egui::Rect {
        let 記録 = self.記録.borrow();
        match 記録.矩形() {
            Some(矩形) => 矩形.eguiへ渡す値(),
            None => panic!("測る行が描かれていない"),
        }
    }
}

fn 押す(位置: egui::Pos2) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(位置),
        common::ボタンの出来事(位置, egui::PointerButton::Primary, true),
    ]
}

fn 放す(位置: egui::Pos2) -> Vec<egui::Event> {
    vec![common::ボタンの出来事(
        位置,
        egui::PointerButton::Primary,
        false,
    )]
}

#[test]
fn 縦スクロールの中の行をつかんで動かすと値が置かれてスクロールは動かない() {
    let 一覧 = 一覧::new();
    一覧.一フレーム(vec![]);
    一覧.一フレーム(vec![]);
    let 始めの矩形 = 一覧.測る行の矩形();
    let 始点 = 始めの矩形.center();
    一覧.一フレーム(押す(始点));
    for 下げる量 in [30.0, 60.0] {
        let 位置 = 始点 - egui::vec2(0.0, 下げる量);
        一覧.一フレーム(vec![egui::Event::PointerMoved(位置)]);
    }
    assert_eq!(
        egui::DragAndDrop::payload::<u32>(&一覧.本体).map(|値| *値),
        Some(測る行)
    );
    一覧.一フレーム(vec![]);
    assert_eq!(一覧.測る行の矩形(), 始めの矩形);
    一覧.一フレーム(vec![egui::Event::PointerMoved(外の遠い点)]);
    一覧.一フレーム(vec![]);
    一覧.一フレーム(vec![]);
    assert_eq!(一覧.測る行の矩形(), 始めの矩形);
}

#[test]
fn 押してすぐ放すとクリックの応答が出て値は置かれない() {
    let 一覧 = 一覧::new();
    一覧.一フレーム(vec![]);
    一覧.一フレーム(vec![]);
    let 点 = 一覧.測る行の矩形().center();
    let mut 集まり = 一覧.一フレーム(押す(点));
    集まり.extend(一覧.一フレーム(放す(点)));
    assert_eq!(集まり, vec![応答::押した]);
    assert!(egui::DragAndDrop::payload::<u32>(&一覧.本体).is_none());
}

thread_local! {
    static 子の出来事: RefCell<Vec<egui::Event>> = const { RefCell::new(Vec::new()) };
    static 子の記録: RefCell<部品の矩形の記録> = RefCell::new(部品の矩形の記録::default());
}

fn 子のビューポートの識別子() -> egui::ViewportId {
    egui::ViewportId::from_hash_of("足場の別のウインドウ")
}

/// 即時のビューポートを開く本体を作り、そのビューポートの中に行の一覧を置いて、1フレーム描く。
fn 別のビューポートを一フレーム(
    本体: &egui::Context,
    出来事: Vec<egui::Event>,
) {
    子の出来事.with(|中| *中.borrow_mut() = 出来事);
    let _ = 本体.run(egui::RawInput::default(), |本体| {
        本体.show_viewport_immediate(
            子のビューポートの識別子(),
            egui::ViewportBuilder::default(),
            |本体, _| {
                let 記録 = 部品の矩形の記録::default();
                子の記録.with(|中| *中.borrow_mut() = 記録.clone());
                egui::CentralPanel::default().show(本体, |ui| {
                    let _ = 行の一覧の木(&記録).描画して集める(ui);
                });
            },
        );
    });
}

fn 子の測る行の矩形() -> egui::Rect {
    子の記録.with(|中| match 中.borrow().矩形() {
        Some(矩形) => 矩形.eguiへ渡す値(),
        None => panic!("別のビューポートの測る行が描かれていない"),
    })
}

#[test]
fn 別のビューポートの行でもつかんで動かすと値が置かれてスクロールは動かない() {
    let 本体 = egui::Context::default();
    本体.set_embed_viewports(false);
    egui::Context::set_immediate_viewport_renderer(|本体, ビューポート| {
        let mut 入力 = egui::RawInput {
            viewport_id: ビューポート.ids.this,
            screen_rect: Some(画面の矩形()),
            events: 子の出来事.with(|中| std::mem::take(&mut *中.borrow_mut())),
            ..Default::default()
        };
        入力.viewports.insert(ビューポート.ids.this, egui::ViewportInfo::default());
        let mut 描く = ビューポート.viewport_ui_cb;
        let _ = 本体.run(入力, |本体| 描く(本体));
    });
    別のビューポートを一フレーム(&本体, vec![]);
    別のビューポートを一フレーム(&本体, vec![]);
    let 始めの矩形 = 子の測る行の矩形();
    let 始点 = 始めの矩形.center();
    別のビューポートを一フレーム(&本体, 押す(始点));
    for 下げる量 in [30.0, 60.0] {
        let 位置 = 始点 - egui::vec2(0.0, 下げる量);
        別のビューポートを一フレーム(&本体, vec![egui::Event::PointerMoved(位置)]);
    }
    assert_eq!(
        egui::DragAndDrop::payload::<u32>(&本体).map(|値| *値),
        Some(測る行)
    );
    別のビューポートを一フレーム(&本体, vec![]);
    assert_eq!(子の測る行の矩形(), 始めの矩形);
    別のビューポートを一フレーム(&本体, vec![egui::Event::PointerMoved(外の遠い点)]);
    別のビューポートを一フレーム(&本体, vec![]);
    別のビューポートを一フレーム(&本体, vec![]);
    assert_eq!(子の測る行の矩形(), 始めの矩形);
}
