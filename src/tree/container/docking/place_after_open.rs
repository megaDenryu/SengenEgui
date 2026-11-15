//! 開く際の置き直し。最大化する前に最小の枠を目的の点へ中心合わせし、OS が最大化を知らせるまで並べ方を保つ。
//! 位置と大きさの命令は、OS が最大化していないと知らせたときだけ送る。倍率や最大化の知らせを待つ上限は120フレームである。
//! 待ちと命令の順は1つの遷移であり、分けると同じ状態を複数のファイルから変えるため、ここにまとめる。

use crate::measure::{物理画素の位置, 縦横の論理画素};
use crate::panel_layout::{ウインドウの出し方, ウインドウの番号};

#[derive(Clone, Copy)]
enum 置き直しの段階 {
    倍率を待つ,
    最大化を待つ,
}

#[derive(Clone, Copy)]
pub(super) struct 開いた後の置き直し {
    物理画素の左上: Option<物理画素の位置>,
    出し方: ウインドウの出し方,
    小さい枠: 縦横の論理画素,
    段階: 置き直しの段階,
    待ったフレーム数: u8,
}

pub(super) enum 置き直しの様子 {
    待っている,
    最大化を確認した(縦横の論理画素),
    無い,
}

impl 開いた後の置き直し {
    pub(super) fn new(
        物理画素の左上: Option<物理画素の位置>,
        出し方: ウインドウの出し方,
        最小の大きさ: egui::Vec2,
    ) -> Self {
        Self {
            物理画素の左上,
            出し方,
            小さい枠: 縦横の論理画素::eguiの大きさから作る(最小の大きさ),
            段階: 置き直しの段階::倍率を待つ,
            待ったフレーム数: 0,
        }
    }

    fn 置き直すことが無い(self) -> bool {
        self.物理画素の左上.is_none()
            && self.出し方 == ウインドウの出し方::位置と大きさのとおり
    }

    fn 記憶の識別子(
        部品の識別子: egui::Id, 番号: ウインドウの番号
    ) -> egui::Id {
        部品の識別子.with(("開いた後の置き直し", 番号))
    }

    pub(super) fn 覚える(
        self,
        eguiの本体: &egui::Context,
        部品の識別子: egui::Id,
        番号: ウインドウの番号,
    ) {
        eguiの本体.data_mut(|記憶域| {
            let 識別 = Self::記憶の識別子(部品の識別子, 番号);
            if self.置き直すことが無い() {
                記憶域.remove::<Self>(識別);
            } else {
                記憶域.insert_temp(識別, self);
            }
        });
    }

    pub(super) fn 済ませる(
        eguiの本体: &egui::Context,
        部品の識別子: egui::Id,
        番号: ウインドウの番号,
    ) -> 置き直しの様子 {
        let 識別 = Self::記憶の識別子(部品の識別子, 番号);
        let Some(mut 置き直し) = eguiの本体.data(|記憶域| 記憶域.get_temp::<Self>(識別))
        else {
            return 置き直しの様子::無い;
        };
        eguiの本体.data_mut(|記憶域| 記憶域.remove::<Self>(識別));
        let 様子 = eguiの本体.input(|入力| 入力.viewport().clone());
        if matches!(置き直し.段階, 置き直しの段階::最大化を待つ) && 様子.maximized == Some(true)
        {
            return 置き直しの様子::最大化を確認した(置き直し.小さい枠);
        }
        if 置き直し.待ったフレーム数 >= 120 {
            return 置き直しの様子::無い;
        }
        置き直し.待ったフレーム数 += 1;
        if 置き直し.位置を渡して置き直しを終えたか(eguiの本体, &様子) {
            return 置き直しの様子::待っている;
        }
        置き直し.覚える(eguiの本体, 部品の識別子, 番号);
        eguiの本体.request_repaint();
        置き直しの様子::待っている
    }

    fn 位置を渡して置き直しを終えたか(
        &mut self,
        eguiの本体: &egui::Context,
        様子: &egui::ViewportInfo,
    ) -> bool {
        if matches!(self.段階, 置き直しの段階::倍率を待つ)
            && 様子.maximized == Some(false)
            && 様子.minimized != Some(true)
            && let Some(倍率) = 様子
                .native_pixels_per_point
                .filter(|倍率| 倍率.is_finite() && *倍率 > 0.0)
            && let Some((外側, 中)) = 様子.outer_rect.zip(様子.inner_rect)
        {
            self.位置を渡す(eguiの本体, 外側, 中, 倍率 * eguiの本体.zoom_factor());
            eguiの本体.request_repaint();
            if self.出し方 == ウインドウの出し方::位置と大きさのとおり {
                return true;
            }
            self.段階 = 置き直しの段階::最大化を待つ;
        }
        false
    }

    fn 位置を渡す(
        self,
        eguiの本体: &egui::Context,
        外側: egui::Rect,
        中: egui::Rect,
        倍率: f32,
    ) {
        let 左上 = self
            .物理画素の左上
            .map(|位置| (位置.eguiへ渡す値().to_vec2() / 倍率).to_pos2());
        if self.出し方 == ウインドウの出し方::最大化 {
            let 小さい枠 = self.小さい枠.eguiへ渡す値();
            let 枠の余白 = (外側.size() - 中.size()).max(egui::Vec2::ZERO);
            let 中心 = 左上.unwrap_or(外側.min);
            eguiの本体.send_viewport_cmd(egui::ViewportCommand::InnerSize(小さい枠));
            eguiの本体.send_viewport_cmd(egui::ViewportCommand::OuterPosition(
                中心 - (小さい枠 + 枠の余白) * 0.5,
            ));
            eguiの本体.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
        } else if let Some(左上) = 左上 {
            eguiの本体.send_viewport_cmd(egui::ViewportCommand::OuterPosition(左上));
        }
    }
}
