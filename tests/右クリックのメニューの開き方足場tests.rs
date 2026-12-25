//! 右クリックメニューがどこで開くかの足場テスト。結果を見たら消す。

mod common;

use std::cell::RefCell;

use common::ボタンの出来事;
use sengen_egui::{
    ノード, ボタン, モーダル, 付け足せる, 子, 文字表示, 横並び, 縦積み, 落とし先,
    部品の矩形の記録,
};

#[derive(Clone, PartialEq, Debug)]
enum 応答 {
    行を押した,
    項目を押した,
}

#[derive(Clone, Default)]
struct 記録の組 {
    外側だけの行: 部品の矩形の記録,
    内側の行: 部品の矩形の記録,
    内側の行のボタン: 部品の矩形の記録,
    内側の項目: 部品の矩形の記録,
    外側の項目: 部品の矩形の記録,
}

#[derive(Clone, Copy)]
enum 上に重ねる物 {
    無し,
    モーダル,
}

struct 画面 {
    本体: egui::Context,
    時刻: f64,
    上: 上に重ねる物,
    最後の記録: RefCell<記録の組>,
}

impl 画面 {
    fn new(上: 上に重ねる物) -> Self {
        let mut 画面 = Self {
            本体: egui::Context::default(),
            時刻: 0.0,
            上,
            最後の記録: RefCell::default(),
        };
        画面.描く(vec![]);
        画面.描く(vec![]);
        画面
    }

    fn 木を組む(&self) -> ノード<応答> {
        let 記録 = 記録の組::default();
        self.最後の記録.replace(記録.clone());
        let 内側の行 = 落とし先(
            横並び(子![
                ボタン("内側の行", 応答::行を押した).矩形を記録する(&記録.内側の行のボタン)
            ]),
            |_: u32| 応答::行を押した,
        )
        .右クリックメニュー(子![
            ボタン("内側の項目", 応答::項目を押した).矩形を記録する(&記録.内側の項目)
        ])
        .矩形を記録する(&記録.内側の行);
        let 外側 = 縦積み(子![
            文字表示("外側だけの行").矩形を記録する(&記録.外側だけの行),
            内側の行,
        ])
        .右クリックメニュー(子![
            ボタン("外側の項目", 応答::項目を押した).矩形を記録する(&記録.外側の項目)
        ]);
        match self.上 {
            上に重ねる物::無し => 縦積み(子![外側]).into(),
            上に重ねる物::モーダル => {
                縦積み(子![外側, モーダル("上の画面", true, 子![文字表示("上")])]).into()
            }
        }
    }

    fn 描く(&mut self, 出来事: Vec<egui::Event>) -> Vec<応答> {
        self.時刻 += 0.05;
        let 入力 = egui::RawInput {
            time: Some(self.時刻),
            events: 出来事,
            ..Default::default()
        };
        let mut 集まり = Vec::new();
        let _ = self.本体.run(入力, |本体| {
            egui::CentralPanel::default().show(本体, |ui| {
                集まり.extend(self.木を組む().描画して集める(ui));
            });
        });
        集まり
    }

    // 押して、指定の秒数の後に指定の位置で放し、メニューの大きさが決まるまで描く。
    fn 押して放す(
        &mut self,
        ボタン: egui::PointerButton,
        押す位置: egui::Pos2,
        放す位置: egui::Pos2,
        秒数: f64,
    ) -> Vec<応答> {
        let mut 集まり = self.描く(vec![
            egui::Event::PointerMoved(押す位置),
            ボタンの出来事(押す位置, ボタン, true),
        ]);
        self.時刻 += 秒数;
        集まり.extend(self.描く(vec![
            egui::Event::PointerMoved(放す位置),
            ボタンの出来事(放す位置, ボタン, false),
        ]));
        集まり.extend(self.描く(vec![]));
        集まり.extend(self.描く(vec![]));
        集まり
    }

    fn 右クリックする(&mut self, 位置: egui::Pos2) {
        self.押して放す(egui::PointerButton::Secondary, 位置, 位置, 0.0);
    }

    fn 矩形(&self, 選ぶ: fn(&記録の組) -> &部品の矩形の記録) -> egui::Rect {
        let 記録 = self.最後の記録.borrow();
        let Some(矩形) = 選ぶ(&記録).見える矩形() else {
            panic!("部品が描かれていない");
        };
        矩形.eguiへ渡す値()
    }

    // 内側のメニューと外側のメニューのそれぞれが出ているか。
    fn 出ているメニュー(&self) -> (bool, bool) {
        let 記録 = self.最後の記録.borrow();
        (
            記録.内側の項目.見える矩形().is_some(),
            記録.外側の項目.見える矩形().is_some(),
        )
    }
}

#[test]
fn 子の中の部品の上の右クリックでは内側のメニューだけが開く() {
    let mut 画面 = 画面::new(上に重ねる物::無し);
    let 位置 = 画面.矩形(|記録| &記録.内側の行のボタン).center();
    画面.右クリックする(位置);
    assert_eq!(画面.出ているメニュー(), (true, false));
}

#[test]
fn 落とし先の枠と横並びを挟んだ行は枠の内側の余白でも部品の外でも開く() {
    let mut 画面 = 画面::new(上に重ねる物::無し);
    let 行 = 画面.矩形(|記録| &記録.内側の行);
    画面.右クリックする(行.min + egui::vec2(1.0, 1.0));
    assert_eq!(画面.出ているメニュー(), (true, false));
}

#[test]
fn 内側のメニューの外の右クリックでは外側のメニューが開く() {
    let mut 画面 = 画面::new(上に重ねる物::無し);
    let 位置 = 画面.矩形(|記録| &記録.外側だけの行).center();
    画面.右クリックする(位置);
    assert_eq!(画面.出ているメニュー(), (false, true));
}

#[test]
fn モーダルが上に重なる所の右クリックでは開かない() {
    let mut 画面 = 画面::new(上に重ねる物::モーダル);
    let 位置 = 画面.矩形(|記録| &記録.内側の行のボタン).center();
    画面.右クリックする(位置);
    assert_eq!(画面.出ているメニュー(), (false, false));
}

#[test]
fn 右ボタンの長押しでは開かない() {
    let mut 画面 = 画面::new(上に重ねる物::無し);
    let 位置 = 画面.矩形(|記録| &記録.内側の行のボタン).center();
    画面.押して放す(egui::PointerButton::Secondary, 位置, 位置, 1.0);
    assert_eq!(画面.出ているメニュー(), (false, false));
}

#[test]
fn 右ボタンのドラッグでは開かない() {
    let mut 画面 = 画面::new(上に重ねる物::無し);
    let 位置 = 画面.矩形(|記録| &記録.内側の行のボタン).center();
    画面.押して放す(egui::PointerButton::Secondary, 位置, 位置 + egui::vec2(60.0, 0.0), 0.0);
    assert_eq!(画面.出ているメニュー(), (false, false));
}

#[test]
fn 子のボタンの左クリックは今までどおり届く() {
    let mut 画面 = 画面::new(上に重ねる物::無し);
    let 位置 = 画面.矩形(|記録| &記録.内側の行のボタン).center();
    let 応答list = 画面.押して放す(egui::PointerButton::Primary, 位置, 位置, 0.0);
    assert_eq!(応答list, vec![応答::行を押した]);
    assert_eq!(画面.出ているメニュー(), (false, false));
}

#[test]
fn 開いたメニューの項目は押せる() {
    let mut 画面 = 画面::new(上に重ねる物::無し);
    let 位置 = 画面.矩形(|記録| &記録.内側の行のボタン).center();
    画面.右クリックする(位置);
    let 項目の位置 = 画面.矩形(|記録| &記録.内側の項目).center();
    let 応答list = 画面.押して放す(egui::PointerButton::Primary, 項目の位置, 項目の位置, 0.0);
    assert_eq!(応答list, vec![応答::項目を押した]);
}
