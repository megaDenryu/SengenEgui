//! 足場テスト。色の編集画面の色の面・色相のスライダー・数の欄のドラッグを Escape で打ち切ると始める前の色が発し、画面は開いたままになることと、
//! ドラッグしていないときの Escape は色を変えずに画面を閉じることをテストする。

mod common;

use std::cell::Cell;

use common::output::入力を指定して描画する;
use common::{キー押下, ボタンの出来事, 左クリックする};
use sengen_egui::{ノード, 値のドラッグがこの描画で取りやめられたか, 色, 色選択};

#[derive(Clone, Copy, PartialEq, Debug)]
enum 応答 {
    変えた(色),
    取りやめた(色),
}

const 始めの色: 色 = 色::from_rgb(200, 60, 40);
const ボタンの位置: egui::Pos2 = egui::pos2(20.0, 16.0);
const 色の面の頂点の数: usize = 37 * 37;
const スライダーの頂点の数: usize = 37 * 2;

struct 画面 {
    本体: egui::Context,
    色: Cell<色>,
}

impl 画面 {
    fn 開く() -> Self {
        let 画面 = Self {
            本体: egui::Context::default(),
            色: Cell::new(始めの色),
        };
        let _ = 左クリックする(&画面.本体, ボタンの位置, &|| 画面.木());
        for _ in 0..3 {
            let _ = 画面.描く(vec![]);
        }
        画面
    }

    fn 木(&self) -> ノード<応答> {
        色選択(self.色.get(), 応答::変えた)
            .ドラッグを取りやめたら発する(応答::取りやめた)
            .into()
    }

    fn 描く(&self, 出来事一覧: Vec<egui::Event>) -> (Vec<応答>, egui::FullOutput) {
        let 入力 = egui::RawInput {
            events: 出来事一覧,
            ..Default::default()
        };
        let (応答一覧, 出力) = 入力を指定して描画する(&self.本体, 入力, &|| self.木());
        for 応答 in &応答一覧 {
            match 応答 {
                応答::変えた(新しい色) | 応答::取りやめた(新しい色) => self.色.set(*新しい色),
            }
        }
        (応答一覧, 出力)
    }

    fn 矩形(&self, 頂点の数: usize) -> Option<egui::Rect> {
        let (_, 出力) = self.描く(vec![]);
        出力.shapes.iter().find_map(|図形| 網の矩形(&図形.shape, 頂点の数))
    }

    fn 画面が開いているか(&self) -> bool {
        let _ = self.描く(vec![]);
        self.矩形(色の面の頂点の数).is_some()
    }

    fn 数の欄の位置(&self) -> egui::Pos2 {
        let (_, 出力) = self.描く(vec![]);
        出力
            .shapes
            .iter()
            .find_map(|図形| 文字の中心(&図形.shape, "R "))
            .unwrap_or_else(|| panic!("R の欄が無い"))
    }

    fn 押して動かす(&self, 始点: egui::Pos2, 終点: egui::Pos2) -> Vec<応答> {
        let (mut 応答一覧, _) = self.描く(vec![
            egui::Event::PointerMoved(始点),
            ボタンの出来事(始点, egui::PointerButton::Primary, true),
        ]);
        for 位置 in [始点.lerp(終点, 0.5), 終点] {
            応答一覧.extend(self.描く(vec![egui::Event::PointerMoved(位置)]).0);
        }
        応答一覧
    }

    fn escape(&self) -> Vec<応答> {
        let (応答一覧, _) = self.描く(vec![キー押下(egui::Key::Escape, egui::Modifiers::NONE)]);
        let _ = self.描く(vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: false,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }]);
        応答一覧
    }

    fn 打ち切って放すと始めの色に戻る(&self, 始点: egui::Pos2, 終点: egui::Pos2) {
        let 動かした応答 = self.押して動かす(始点, 終点);
        assert_ne!(self.色.get(), 始めの色, "{動かした応答:?}");
        assert_eq!(self.escape(), vec![応答::取りやめた(始めの色)]);
        let 先 = 終点 + egui::vec2(10.0, 10.0);
        assert!(self.描く(vec![egui::Event::PointerMoved(先)]).0.is_empty());
        let 放す = ボタンの出来事(先, egui::PointerButton::Primary, false);
        assert!(self.描く(vec![放す]).0.is_empty());
        assert_eq!(self.色.get(), 始めの色);
        assert!(self.画面が開いているか());
        assert!(self.escape().is_empty());
        assert!(!self.画面が開いているか());
        assert_eq!(self.色.get(), 始めの色);
    }
}

fn 網の矩形(図形: &egui::Shape, 頂点の数: usize) -> Option<egui::Rect> {
    match 図形 {
        egui::Shape::Mesh(網) if 網.vertices.len() == 頂点の数 => Some(網.calc_bounds()),
        egui::Shape::Vec(一覧) => 一覧.iter().find_map(|中| 網の矩形(中, 頂点の数)),
        _ => None,
    }
}

fn 文字の中心(図形: &egui::Shape, 先頭: &str) -> Option<egui::Pos2> {
    match 図形 {
        egui::Shape::Text(文字) if 文字.galley.text().starts_with(先頭) => {
            Some(文字.visual_bounding_rect().center())
        }
        egui::Shape::Vec(一覧) => 一覧.iter().find_map(|中| 文字の中心(中, 先頭)),
        _ => None,
    }
}

#[test]
fn 色の面のドラッグを打ち切ると始める前の色を発する() {
    let 画面 = 画面::開く();
    let 面 = 画面.矩形(色の面の頂点の数).unwrap_or_else(|| panic!("色の面が無い"));
    画面.打ち切って放すと始めの色に戻る(面.center(), 面.center() + egui::vec2(-60.0, 40.0));
}

#[test]
fn 色の面を押しただけで打ち切っても始める前の色に戻る() {
    let 画面 = 画面::開く();
    let 面 = 画面.矩形(色の面の頂点の数).unwrap_or_else(|| panic!("色の面が無い"));
    画面.打ち切って放すと始めの色に戻る(面.center(), 面.center() + egui::vec2(1.0, 0.0));
}

#[test]
fn 色相のスライダーのドラッグを打ち切ると始める前の色を発する() {
    let 画面 = 画面::開く();
    let スライダー = 画面.矩形(スライダーの頂点の数).unwrap_or_else(|| panic!("色相のスライダーが無い"));
    画面.打ち切って放すと始めの色に戻る(スライダー.center(), スライダー.center() + egui::vec2(60.0, 0.0));
}

#[test]
fn 数の欄のドラッグを打ち切ると始める前の色を発する() {
    let 画面 = 画面::開く();
    let 欄 = 画面.数の欄の位置();
    画面.打ち切って放すと始めの色に戻る(欄, 欄 + egui::vec2(60.0, 0.0));
}

#[test]
fn ドラッグしていないときの打ち切りは色を変えずに画面を閉じる() {
    let 画面 = 画面::開く();
    let 面 = 画面.矩形(色の面の頂点の数).unwrap_or_else(|| panic!("色の面が無い"));
    let 終点 = 面.center() + egui::vec2(-60.0, 40.0);
    let _ = 画面.押して動かす(面.center(), 終点);
    let _ = 画面.描く(vec![ボタンの出来事(終点, egui::PointerButton::Primary, false)]);
    let 確定した色 = 画面.色.get();
    assert_ne!(確定した色, 始めの色);
    assert!(画面.escape().is_empty());
    assert!(!画面.画面が開いているか());
    assert_eq!(画面.色.get(), 確定した色);
}

#[test]
fn 利用する側が先にescapeを消しても打ち切りを知らせて画面は開いたままになる() {
    let 画面 = 画面::開く();
    let 面 = 画面.矩形(色の面の頂点の数).unwrap_or_else(|| panic!("色の面が無い"));
    let _ = 画面.押して動かす(面.center(), 面.center() + egui::vec2(-60.0, 40.0));
    let mut 知らせ = false;
    let mut 応答一覧 = Vec::new();
    let 入力 = egui::RawInput {
        events: vec![キー押下(egui::Key::Escape, egui::Modifiers::NONE)],
        ..Default::default()
    };
    let _ = 画面.本体.run(入力, |本体| {
        知らせ = 値のドラッグがこの描画で取りやめられたか(本体);
        本体.input_mut(|入力| 入力.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        egui::CentralPanel::default().show(本体, |ui| {
            応答一覧.extend(画面.木().描画して集める(ui));
        });
        assert!(値のドラッグがこの描画で取りやめられたか(本体));
    });
    assert!(知らせ);
    assert_eq!(応答一覧, vec![応答::取りやめた(始めの色)]);
    画面.色.set(始めの色);
    assert!(画面.画面が開いているか());
}

#[test]
fn 同じ描画を描き直しても取りやめの応答が最後の回に残る() {
    let 画面 = 画面::開く();
    let 面 = 画面.矩形(色の面の頂点の数).unwrap_or_else(|| panic!("色の面が無い"));
    画面.押して動かす(面.center(), 面.center() + egui::vec2(-60.0, 40.0));
    let 入力 = egui::RawInput {
        events: vec![キー押下(egui::Key::Escape, egui::Modifiers::NONE)],
        ..Default::default()
    };
    let 回ごと = std::cell::RefCell::new(Vec::new());
    let _ = 画面.本体.run(入力, |本体| {
        egui::CentralPanel::default().show(本体, |ui| {
            回ごと.borrow_mut().push(画面.木().描画して集める(ui));
        });
        if 回ごと.borrow().len() == 1 {
            本体.request_discard("足場テスト");
        }
    });
    assert_eq!(回ごと.into_inner(), vec![vec![応答::取りやめた(始めの色)]; 2]);
}
