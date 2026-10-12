//! メインでないウインドウを OS のウインドウとして開く試験の段取り。egui の本体へ即時のビューポートを描く役を登録し、
//! 開いたウインドウの画面の上の矩形と閉じる要求を、試験から決められるようにする。描く役は eframe と同じく、
//! ビューポートごとの入力でそのビューポートの中身を組む。

use std::cell::RefCell;

use super::docking::{試験の並べ方, 試験の画面};

thread_local! {
    static 開いたウインドウの様子: RefCell<(egui::Rect, bool)> =
        const { RefCell::new((egui::Rect::NOTHING, false)) };
}

impl 試験の画面 {
    /// 並べ方を描く画面。メインでないウインドウは、画面の上の矩形に置いた OS のウインドウとして開く。
    pub fn fromビューポートを開く(
        並べ方: 試験の並べ方,
        開いたウインドウの矩形: egui::Rect,
    ) -> Self {
        let 画面 = Self::new(並べ方);
        画面.本体.set_embed_viewports(false);
        開いたウインドウの様子.with(|様子| *様子.borrow_mut() = (開いたウインドウの矩形, false));
        egui::Context::set_immediate_viewport_renderer(|本体, ビューポート| {
            let (矩形, 閉じる) = 開いたウインドウの様子.with(|様子| *様子.borrow());
            let 様子 = egui::ViewportInfo {
                inner_rect: Some(矩形),
                outer_rect: Some(矩形),
                events: if 閉じる {
                    vec![egui::ViewportEvent::Close]
                } else {
                    Vec::new()
                },
                ..Default::default()
            };
            let 入力 = egui::RawInput {
                viewport_id: ビューポート.ids.this,
                viewports: std::iter::once((ビューポート.ids.this, 様子)).collect(),
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, 矩形.size())),
                ..Default::default()
            };
            let mut 描く = ビューポート.viewport_ui_cb;
            let _ = 本体.run(入力, |本体| 描く(本体));
        });
        画面
    }

    /// 開いたウインドウの OS の閉じるボタンを押したことにする。
    pub fn 開いたウインドウを閉じる要求を出す(&self) {
        開いたウインドウの様子.with(|様子| 様子.borrow_mut().1 = true);
    }
}
