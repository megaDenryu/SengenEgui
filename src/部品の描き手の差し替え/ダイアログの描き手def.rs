//! @contract モーダルとウィンドウは、描き手が当たっているかを1回だけ読んで、枠と場所の両方を作る。

#[path = "ウィンドウの題の行.rs"]
mod ウィンドウの題の行;

use std::sync::Arc;

use super::取った場所def::取った場所;
use super::指定された面def::指定された面;
use super::描かれた文字def::描かれた文字;
use super::適用中の描き手def::適用中の描き手;
use super::部品の描き手def::部品の描き手;
use super::部品の状態def::部品の状態;
use super::部品の種類def::部品の種類;
use super::面を消す::枠の塗りと線と影を消す;

/// @contract ダイアログの描き手とは、モーダルかウィンドウを描く1回のあいだ使う、枠と、当たっているときの描き手の組のことである。
/// 当たっているときの枠は、塗りと線と影を消したものである。描き手を1回だけ読んで作るため、枠だけ・場所だけが有る組は作れない。
pub(crate) enum ダイアログの描き手 {
    当たっていない {
        枠: egui::Frame,
    },
    当たっている {
        描き手: Arc<dyn 部品の描き手>,
        枠: egui::Frame,
    },
}

impl ダイアログの描き手 {
    /// @contract 元の枠は、egui の既定の枠（モーダルは `Frame::popup`、ウィンドウは `Frame::window`）を、egui の本体の見た目から作ったものである。
    pub(crate) fn 読む(ui: &egui::Ui, 元の枠: egui::Frame) -> Self {
        match 適用中の描き手::read描き手(ui.ctx()) {
            Some(描き手) => Self::当たっている {
                描き手,
                枠: 枠の塗りと線と影を消す(元の枠),
            },
            None => Self::当たっていない { 枠: 元の枠 },
        }
    }

    /// @contract 描き手がモーダルの枠の余白を答えれば、枠の矩形の縁から中身までの長さが、答えた値とちょうど等しくなる枠にする。
    pub(crate) fn readモーダルの描き手(ui: &egui::Ui) -> Self {
        match Self::読む(ui, egui::Frame::popup(&ui.ctx().style())) {
            Self::当たっている { 描き手, 枠 } => {
                let 枠 = match 描き手.モーダルの枠の余白() {
                    // @external egui は、枠の縁から中身までの長さに、内側の余白のほかに線の太さも足す。
                    Some(余白) => 枠
                        .stroke(egui::Stroke::NONE)
                        .inner_margin(余白.eguiへ渡す値()),
                    None => 枠,
                };
                Self::当たっている { 描き手, 枠 }
            }
            描き手無し @ Self::当たっていない { .. } => 描き手無し,
        }
    }

    /// @contract 枠の矩形の縁から中身までの長さの、横の合計と縦の合計である。
    pub(crate) fn 枠の余白(&self) -> egui::Vec2 {
        let (Self::当たっていない { 枠 } | Self::当たっている { 枠, .. }) = self;
        枠.total_margin().sum()
    }

    pub(crate) fn モーダルへ当てる(&self, モーダル: egui::Modal) -> egui::Modal {
        let (Self::当たっていない { 枠 } | Self::当たっている { 枠, .. }) = self;
        モーダル.frame(*枠)
    }

    /// @contract 当たっていれば、消した枠をウィンドウへ当てる。当たっていなければ、ウィンドウをそのまま返す。
    pub(crate) fn ウィンドウへ当てる<'a>(
        &self,
        ウィンドウ: egui::Window<'a>,
    ) -> egui::Window<'a> {
        match self {
            Self::当たっている { 枠, .. } => ウィンドウ.frame(*枠),
            Self::当たっていない { .. } => ウィンドウ,
        }
    }

    /// @contract 第1段階。クロージャの中で、内側の Ui を使って場所を取る。図形は、その Ui の切り抜きでなく画面全体で切り抜く。
    /// 枠の余白と輪郭は、クロージャの Ui の外側にあるためである。
    pub(crate) fn 場所を取る(&self, 内側: &egui::Ui) -> 取った場所 {
        match self {
            Self::当たっている { 描き手, .. } => {
                let 画面全体 = 内側.ctx().screen_rect();
                取った場所::from描き手と筆(
                    内側,
                    描き手.clone(),
                    内側.painter().clone().with_clip_rect(画面全体),
                )
            }
            Self::当たっていない { .. } => 取った場所::取らない(),
        }
    }

    /// @contract 第2段階。モーダルの中身の矩形から枠の全体の矩形を求めて、図形を入れる。当たっていなければ何もしない。
    /// 題名の矩形と色は、モーダルに題名を付けたときだけあり、描き手へダイアログの文字として渡す。
    pub(crate) fn モーダルの図形を入れる(
        &self,
        場所: 取った場所,
        中身の矩形: egui::Rect,
        題名: Option<描かれた文字>,
    ) {
        if let Self::当たっている { 枠, .. } = self {
            場所.文字を添えて図形を入れる(
                部品の種類::ダイアログ,
                枠.widget_rect(中身の矩形),
                題名,
                部品の状態::default(),
                指定された面::無し,
            );
        }
    }
}
