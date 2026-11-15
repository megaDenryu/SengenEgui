//! メインでないウインドウを開く工程。並べ方のメインでないウインドウ1つにつき egui の即時のビューポートを開き、その中で枠を描く。
//! 即時のビューポートは呼んだその場で中身を組むため、エディターの状態を借りて毎フレーム画面を組む SengenEgui の作りに合う。
//! egui の本体がビューポートを埋め込む設定のとき（OS のウインドウを開けない環境や試験）は、メインのウインドウの中へ浮いたウインドウとして重ねて描く。
//! OS のウインドウの閉じるボタンと、利用者がウインドウを動かしたり大きさを変えたりしたことを、並べ方の操作として返す（os_window.rs）。

use super::component_id::容器の部品の識別子;
use super::contents::パネルの中身List;
use super::os_window::OSのウインドウの様子;
use super::place_after_open::{置き直しの様子, 開いた後の置き直し};
use super::title_bar::メインのウインドウの題の帯;
use super::viewport_builder::{
    ビューポートの設定の作り方, メインでないウインドウの重なり
};
use super::window_area::{
    ウインドウの矩形の取り方, 一つのウインドウの描き方
};
use super::タブを足すメニュー::候補を作る関数;
use crate::panel_layout::{
    ウインドウの識別子, パネルの並べ方, パネルの識別子, メインでないウインドウ, 並べ方の操作,
};

/// メインでないウインドウの開き方とは、1つのメインでないウインドウを開くための、部品の識別子と、並べ方と、開くウインドウと、パネルの中身の組のことである。
pub(super) struct メインでないウインドウの開き方<'描画, M, P> {
    pub(super) 部品: 容器の部品の識別子,
    pub(super) 並べ方: &'描画 パネルの並べ方<P>,
    pub(super) ウインドウ: &'描画 メインでないウインドウ<P>,
    pub(super) 中身: &'描画 パネルの中身List<M, P>,
    pub(super) 候補を作る: Option<&'描画 候補を作る関数<M, P>>,
    pub(super) 重なり: メインでないウインドウの重なり,
}

impl<M: Clone, P: パネルの識別子> メインでないウインドウの開き方<'_, M, P> {
    /// ビューポートを開いて中の枠を描き、利用者の操作から作った並べ方の操作を返す。中身が発した応答は引数へ積む。
    pub(super) fn 開く(
        &self,
        eguiの本体: &egui::Context,
        発行した応答: &mut Vec<M>,
    ) -> Vec<並べ方の操作<P>> {
        let 識別子 = self
            .部品
            .メインでないウインドウのビューポート(self.ウインドウ.番号());
        let 作り方 = ビューポートの設定の作り方 {
            部品の識別子: self.部品.eguiの識別子(),
            ウインドウ: self.ウインドウ,
            中身: self.中身,
            重なり: self.重なり,
        };
        let 設定 = 作り方.作る(eguiの本体);
        eguiの本体.show_viewport_immediate(識別子, 設定, |中の本体, 種類| match 種類 {
            egui::ViewportClass::Embedded => self.重ねて描く(中の本体, 発行した応答),
            egui::ViewportClass::Root
            | egui::ViewportClass::Deferred
            | egui::ViewportClass::Immediate => {
                self.ビューポートに描く(中の本体, 発行した応答)
            }
        })
    }

    fn 描き方(
        &self,
        矩形の取り方: ウインドウの矩形の取り方,
    ) -> 一つのウインドウの描き方<'_, M, P> {
        一つのウインドウの描き方 {
            部品の識別子: self.部品.eguiの識別子(),
            並べ方: self.並べ方,
            ウインドウ: ウインドウの識別子::メインでない(
                self.ウインドウ.番号(),
            ),
            中身: self.中身,
            候補を作る: self.候補を作る,
            矩形の取り方,
            題の帯: メインのウインドウの題の帯::OSに任せる,
        }
    }

    fn ビューポートに描く(
        &self,
        eguiの本体: &egui::Context,
        発行した応答: &mut Vec<M>,
    ) -> Vec<並べ方の操作<P>> {
        let mut 操作の並び = egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(eguiの本体, |ui| {
                self.描き方(ウインドウの矩形の取り方::ビューポートの全体)
                    .描く(ui, 発行した応答)
                    .1
            })
            .inner;
        let 置き直し = 開いた後の置き直し::済ませる(
            eguiの本体,
            self.部品.eguiの識別子(),
            self.ウインドウ.番号(),
        );
        if 置き直し == 置き直しの様子::無い {
            操作の並び.extend(
                OSのウインドウの様子::from今のビューポート(eguiの本体).to操作(self.ウインドウ),
            );
        }
        操作の並び
    }

    fn 重ねて描く(
        &self,
        eguiの本体: &egui::Context,
        発行した応答: &mut Vec<M>,
    ) -> Vec<並べ方の操作<P>> {
        let 番号 = self.ウインドウ.番号();
        let 位置と大きさ = self.ウインドウ.位置と大きさ();
        let mut 開いている = true;
        let 描いた = egui::Window::new(self.中身.最初の枠の題名(self.ウインドウ.木()))
            .id(self.部品.eguiの識別子().with(("重ねたウインドウ", 番号)))
            .default_pos(位置と大きさ.外側の左上().eguiの位置へ渡す値())
            .default_size(位置と大きさ.中の大きさ().eguiへ渡す値())
            .open(&mut 開いている)
            .show(eguiの本体, |ui| {
                self.描き方(ウインドウの矩形の取り方::パネルを並べる領域)
                    .描く(ui, 発行した応答)
                    .1
            });
        let mut 操作の並び = 描いた.and_then(|描いた| 描いた.inner).unwrap_or_default();
        if !開いている {
            操作の並び.push(並べ方の操作::ウインドウを閉じる(番号));
        }
        操作の並び
    }
}
