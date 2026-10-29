//! メインでないウインドウを OS のウインドウとして開く試験の段取り。egui の本体へ即時のビューポートを描く役を登録し、
//! 開いたウインドウの画面の上の矩形・表示倍率・閉じる要求・ポインタの出来事を、試験から決められるようにする。
//! 描く役は eframe と同じく、ビューポートごとの入力でそのビューポートの中身を組み、前の設定と新しい設定の差から OS のウインドウへの命令を作る。

use std::cell::RefCell;

use super::docking::{試験の並べ方, 試験の画面};
use super::docking_viewport_input::ビューポートの入力;

/// 開いたウインドウの様子とは、試験の描く役が開いたウインドウへ渡す入力と、描く役が受け取った設定と命令の組のことである。
#[derive(Default)]
pub struct 開いたウインドウの様子 {
    /// 中の矩形（そのウインドウの論理画素）。None なら OS が位置を知らせない（最小化中など）。
    pub 矩形: Option<egui::Rect>,
    pub 倍率: f32,
    pub 閉じる要求: bool,
    pub 出来事: Vec<egui::Event>,
    pub 前の設定: Option<egui::ViewportBuilder>,
    pub 出た命令: Vec<egui::ViewportCommand>,
    pub 受け取った設定: Vec<egui::ViewportBuilder>,
    pub 描いたビューポート: Vec<egui::ViewportId>,
    pub 描いた出力: Option<egui::FullOutput>,
}

thread_local! {
    static 様子: RefCell<開いたウインドウの様子> = RefCell::new(開いたウインドウの様子::default());
}

impl 試験の画面 {
    /// 並べ方を描く画面。メインでないウインドウは、画面の上の矩形に置いた OS のウインドウとして開く。
    pub fn fromビューポートを開く(
        並べ方: 試験の並べ方,
        矩形: Option<egui::Rect>,
        倍率: f32,
    ) -> Self {
        let 画面 = Self::new(並べ方);
        画面.本体.set_embed_viewports(false);
        様子.with(|中| {
            *中.borrow_mut() = 開いたウインドウの様子 {
                矩形,
                倍率,
                ..Default::default()
            }
        });
        egui::Context::set_immediate_viewport_renderer(|本体, ビューポート| {
            let 入力 = 様子.with(|中| {
                ビューポートの入力(
                    &mut 中.borrow_mut(),
                    ビューポート.ids.this,
                    &ビューポート.builder,
                )
            });
            let mut 描く = ビューポート.viewport_ui_cb;
            let 出力 = 本体.run(入力, |本体| 描く(本体));
            様子.with(|中| 中.borrow_mut().描いた出力 = Some(出力));
        });
        画面
    }

    /// 開いたウインドウの様子を書き換える。
    pub fn 開いたウインドウを変える(
        &self,
        変え方: impl FnOnce(&mut 開いたウインドウの様子),
    ) {
        様子.with(|中| 変え方(&mut 中.borrow_mut()));
    }

    /// 描く役がこれまでに描いたビューポートの識別子を、描いた順に並べたもの。
    pub fn 描いたビューポート(&self) -> Vec<egui::ViewportId> {
        様子.with(|中| 中.borrow().描いたビューポート.clone())
    }

    /// 描く役がこれまでに開いたウインドウへ出した命令。
    pub fn 開いたウインドウへの命令(&self) -> Vec<egui::ViewportCommand> {
        様子.with(|中| 中.borrow().出た命令.clone())
    }

    /// 開いたウインドウの中で、左ボタンで始点から終点までドラッグする全フレームを描く。点は開いたウインドウの中の論理画素で渡す。
    pub fn 開いたウインドウで左ドラッグする(
        &mut self,
        始点: egui::Pos2,
        終点: egui::Pos2,
    ) {
        let ボタン =
            |位置, 押した| super::ボタンの出来事(位置, egui::PointerButton::Primary, 押した);
        let mut 一フレーム = |出来事: Vec<egui::Event>| {
            self.開いたウインドウを変える(|中| 中.出来事 = 出来事);
            let _ = self.描く(vec![]);
        };
        一フレーム(vec![]);
        一フレーム(vec![egui::Event::PointerMoved(始点), ボタン(始点, true)]);
        for 位置 in [始点.lerp(終点, 0.25), 始点.lerp(終点, 0.5), 終点] {
            一フレーム(vec![egui::Event::PointerMoved(位置)]);
        }
        一フレーム(vec![ボタン(終点, false)]);
        一フレーム(vec![]);
    }
}
