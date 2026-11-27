//! タブの帯が OS の題の帯を兼ねるときの役の決め方と、その指定の口。メインのウインドウを OS の題の帯と縁なしで開いたとき、
//! ウインドウの上端に触れる枠のタブの帯の空きでウインドウを動かし、右上の角に触れる枠のタブの帯の右端にウインドウのボタンを置く。
//! ボタンの描き方は window_buttons.rs、縁で大きさを変える工程は window_edge.rs にある。

use super::window_buttons::{
    ウインドウのボタンの並びの幅, ウインドウのボタンを描く
};
use super::パネルを並べる型;
use crate::panel_layout::ウインドウの識別子;

/// 縁に触れているとみなす、枠の辺とウインドウの辺の差。
const 縁に触れる差: f32 = 0.5;

/// メインのウインドウの題の帯とは、メインのウインドウの題の帯を OS とタブの帯のどちらが受け持つかの区別のことである。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum メインのウインドウの題の帯 {
    OSに任せる,
    タブの帯が兼ねる,
}

/// 題の帯の役とは、1つの枠のタブの帯が、OS の題の帯の代わりに受け持つことの区別のことである。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum 題の帯の役 {
    無い,
    ウインドウを動かす, // 帯の空きを掴むとウインドウを動かし、2回押すと最大化と元の大きさを切り替える
    ウインドウを動かしてボタンを置く, // 上に加え、帯の右端に最小化・最大化・閉じるのボタンを置く
}

impl 題の帯の役 {
    /// 枠の矩形がウインドウの上端と右端に触れているかから、その枠のタブの帯の役を決める。メインでないウインドウは OS の題の帯を使うので役は無い。
    pub(super) fn from枠の矩形(
        題の帯: メインのウインドウの題の帯,
        ウインドウ: ウインドウの識別子,
        枠の矩形: egui::Rect,
        ウインドウの矩形: egui::Rect,
    ) -> Self {
        let 兼ねる = 題の帯 == メインのウインドウの題の帯::タブの帯が兼ねる
            && ウインドウ == ウインドウの識別子::メイン;
        let 上端に触れる = (枠の矩形.top() - ウインドウの矩形.top()).abs() <= 縁に触れる差;
        let 右端に触れる =
            (枠の矩形.right() - ウインドウの矩形.right()).abs() <= 縁に触れる差;
        match (兼ねる && 上端に触れる, 右端に触れる) {
            (false, _) => Self::無い,
            (true, false) => Self::ウインドウを動かす,
            (true, true) => Self::ウインドウを動かしてボタンを置く,
        }
    }

    /// タブの帯の右端でウインドウのボタンが占める幅。ボタンを置かない役では0である。
    fn ボタンの幅(self) -> f32 {
        match self {
            Self::ウインドウを動かしてボタンを置く => {
                ウインドウのボタンの並びの幅
            }
            Self::無い | Self::ウインドウを動かす => 0.0,
        }
    }

    /// OS のタイトルバーを兼ねるときのウインドウのボタンを、帯の右端に描き、ボタンを除いたタブを並べる範囲を返す。
    /// ボタンを置かない役では、帯の矩形をそのまま返す。
    pub(super) fn ウインドウのボタンを描いてタブを並べる範囲を返す(
        self,
        ui: &mut egui::Ui,
        ボタンの識別子: egui::Id,
        帯の矩形: egui::Rect,
    ) -> egui::Rect {
        let mut タブの矩形 = 帯の矩形;
        let ボタンの幅 = self.ボタンの幅();
        if ボタンの幅 > 0.0 {
            タブの矩形.max.x = (帯の矩形.right() - ボタンの幅).max(帯の矩形.left());
            let ボタンの矩形 =
                egui::Rect::from_min_max(タブの矩形.right_top(), 帯の矩形.right_bottom());
            ウインドウのボタンを描く(ui, ボタンの識別子, ボタンの矩形);
        }
        タブの矩形
    }

    /// OS のタイトルバーを兼ねるときは、最後のタブの右からウインドウのボタンの左までの空きを、ウインドウを動かす場所にする。
    pub(super) fn 最後のタブの右の空きでウインドウを動かす(
        self,
        ui: &egui::Ui,
        空きの識別子: egui::Id,
        帯の矩形: egui::Rect,
        最後のタブの右端: f32,
    ) {
        if self == Self::無い {
            return;
        }
        let 空き = egui::Rect::from_min_max(
            egui::pos2(最後のタブの右端, 帯の矩形.top()),
            egui::pos2(帯の矩形.right() - self.ボタンの幅(), 帯の矩形.bottom()),
        );
        空きでウインドウを動かす(ui, 空きの識別子, 空き);
    }
}

impl<M, P: PartialEq> パネルを並べる型<M, P> {
    /// メインのウインドウの OS の題の帯の代わりを、タブの帯にさせる。ウインドウの上端に触れる枠のタブの帯の空きを掴むとウインドウを動かし、
    /// 2回押すと最大化と元の大きさを切り替える。右上の角に触れる枠のタブの帯の右端に、最小化・最大化・閉じるのボタンを置く。
    /// 最大化していないときは、ウインドウの縁を掴んで大きさを変えられる。メインでないウインドウは OS の題の帯のままである。
    /// 前提: 起動の部分は、メインのウインドウを OS の題の帯と縁なしで開く（`egui::ViewportBuilder::with_decorations(false)`）。
    pub fn タブの帯をメインのウインドウの題の帯にする(self) -> Self {
        Self {
            題の帯: メインのウインドウの題の帯::タブの帯が兼ねる,
            ..self
        }
    }
}

/// 帯の空きを、ウインドウを動かす所にする。掴んで動かすと OS にウインドウを動かさせ、2回押すと最大化と元の大きさを切り替える。
fn 空きでウインドウを動かす(ui: &egui::Ui, 識別子: egui::Id, 空き: egui::Rect) {
    if 空き.width() <= 0.0 {
        return;
    }
    let 反応 = ui.interact(空き, 識別子, egui::Sense::click_and_drag());
    if 反応.double_clicked() {
        let 最大化している = ui
            .ctx()
            .input(|入力| 入力.viewport().maximized)
            .unwrap_or(false);
        ui.ctx()
            .send_viewport_cmd(egui::ViewportCommand::Maximized(!最大化している));
    } else if 反応.drag_started_by(egui::PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
}
