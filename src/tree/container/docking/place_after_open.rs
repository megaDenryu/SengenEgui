//! 開いた後の置き直し。メインでないウインドウを初めて開いたとき、覚えた位置を物理画素で置き直し、出し方が最大化なら最大化する。
//! egui は新しいウインドウの位置を論理画素で渡し、OS のウインドウを作る層は、作った直後のウインドウがいるモニターの倍率で物理画素へ直す。
//! 位置を測ったウインドウと倍率の違うモニターでは、この直し方が位置を倍率の比だけずらし、別のモニターや画面の外へ出す。
//! そこで、開いた後に OS がウインドウの倍率を知らせた最初のフレームで、物理画素の位置を渡し直す。最大化は置き直した後に行い、
//! 置いたモニターいっぱいに広げる。置き直しを待つあいだは、OS が知らせる位置と大きさを並べ方の操作にしない。

use crate::panel_layout::{ウインドウの出し方, ウインドウの番号};

/// 開いた後の置き直しとは、初めて開いたメインでないウインドウ1つについて、置き直す物理画素の左上と、置いた後の出し方の組のことである。
#[derive(Clone, Copy)]
pub(super) struct 開いた後の置き直し {
    物理画素の左上: Option<egui::Pos2>,
    出し方: ウインドウの出し方,
}

/// 置き直しの様子とは、今描いているウインドウが、置き直しを待っているか、置き直しを持たないかの区別のことである。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum 置き直しの様子 {
    待っている,
    無い,
}

impl 開いた後の置き直し {
    /// 物理画素の左上（分からなければ無い）と、置いた後の出し方から作る。
    pub(super) fn new(
        物理画素の左上: Option<egui::Pos2>, 出し方: ウインドウの出し方
    ) -> Self {
        Self {
            物理画素の左上,
            出し方,
        }
    }

    /// 置き直すことが無いか。物理画素の位置が分からず、最大化もしないなら、egui へ渡した位置と大きさのとおりで済む。
    pub(super) fn 置き直すことが無い(self) -> bool {
        self.物理画素の左上.is_none()
            && self.出し方 == ウインドウの出し方::位置と大きさのとおり
    }

    fn 記憶の識別子(
        部品の識別子: egui::Id, 番号: ウインドウの番号
    ) -> egui::Id {
        部品の識別子.with(("開いた後の置き直し", 番号))
    }

    /// 番号のウインドウを開いた後に置き直すことを、egui の一時記憶へ覚える。
    pub(super) fn 覚える(
        self,
        eguiの本体: &egui::Context,
        部品の識別子: egui::Id,
        番号: ウインドウの番号,
    ) {
        eguiの本体
            .data_mut(|記憶域| 記憶域.insert_temp(Self::記憶の識別子(部品の識別子, 番号), self));
    }

    /// 今描いているビューポートが番号のウインドウなら、覚えた置き直しを、OS が倍率と位置を知らせていれば行って忘れる。
    /// 知らせていなければ次のフレームへ持ち越す。
    pub(super) fn 済ませる(
        eguiの本体: &egui::Context,
        部品の識別子: egui::Id,
        番号: ウインドウの番号,
    ) -> 置き直しの様子 {
        let 識別 = Self::記憶の識別子(部品の識別子, 番号);
        let Some(置き直し) = eguiの本体.data(|記憶域| 記憶域.get_temp::<Self>(識別))
        else {
            return 置き直しの様子::無い;
        };
        let 倍率 = eguiの本体.input(|入力| {
            let 様子 = 入力.viewport();
            様子.outer_rect.and(様子.native_pixels_per_point)
        });
        let Some(表示倍率) = 倍率 else {
            return 置き直しの様子::待っている;
        };
        if let Some(左上) = 置き直し.物理画素の左上 {
            let 倍率 = 表示倍率 * eguiの本体.zoom_factor();
            eguiの本体.send_viewport_cmd(egui::ViewportCommand::OuterPosition(
                (左上.to_vec2() / 倍率).to_pos2(),
            ));
        }
        if 置き直し.出し方 == ウインドウの出し方::最大化 {
            eguiの本体.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
        }
        eguiの本体.data_mut(|記憶域| 記憶域.remove::<Self>(識別));
        置き直しの様子::待っている
    }
}
