//! メインでないウインドウを開く工程。並べ方のメインでないウインドウ1つにつき egui の即時のビューポートを開き、その中で枠を描く。
//! 即時のビューポートは呼んだその場で中身を組むため、エディターの状態を借りて毎フレーム画面を組む SengenEgui の作りに合う。
//! egui の本体がビューポートを埋め込む設定のとき（OS のウインドウを開けない環境やテスト）は、メインのウインドウの中へ浮いたウインドウとして重ねて描く。
//! 開いた後の置き直しから設定と復元寸法を受け取り、結果に従って命令を送る。OS の様子からの変換は並べ方の操作だけを返す。
//! OS のウインドウと埋め込んだウインドウは同じ開き方の入力を共有するため、開く方法の選択と描画をここにまとめる。

use super::component_id::容器の部品の識別子;
use super::contents::パネルの中身List;
use super::os_window::OSのウインドウの様子;
use super::place_after_open::{置き直しの結果, 開いた後の置き直し};
use super::tab_strip::タブの帯の指定;
use super::title_bar::メインのウインドウの題の帯;
use super::viewport_builder::{
    ビューポートの設定の作り方, メインでないウインドウの重なり
};
use super::window_area::{
    ウインドウの矩形の取り方, 一つのウインドウの描き方
};
use super::ウインドウごとの部品の様子def::{
    メインでないウインドウの部品の様子, 入力の焦点を失ったウインドウのメニューを閉じる,
};
use super::タブを足すメニュー::タブを足す候補;
use super::枠の描き手def::枠の描き手;
use crate::panel_layout::{
    ウインドウの番号, ウインドウの識別子, パネルの並べ方, パネルの識別子, メインでないウインドウ,
    並べ方の操作,
};
use crate::tree::ノード;

/// メインでないウインドウの開き方とは、1つのメインでないウインドウを開くための、部品の識別子と、並べ方と、開くウインドウと、パネルの中身の組のことである。
pub(super) struct メインでないウインドウの開き方<'描画, M, P> {
    pub(super) 部品: 容器の部品の識別子,
    pub(super) 並べ方: &'描画 パネルの並べ方<P>,
    pub(super) ウインドウ: &'描画 メインでないウインドウ<P>,
    pub(super) 中身: &'描画 パネルの中身List<M, P>,
    pub(super) タブを足す候補: &'描画 タブを足す候補<M, P>,
    pub(super) 帯の指定: タブの帯の指定,
    pub(super) 重なり: メインでないウインドウの重なり,
    pub(super) 描き手: &'描画 dyn 枠の描き手<P>,
    pub(super) 重ねる物list: &'描画 [(ウインドウの番号, ノード<M>)],
}

/// メインでないウインドウの描画結果とは、1つのメインでないウインドウを描いて得た、利用者の操作から作った並べ方の操作と、部品の様子の組のことである。
pub(super) struct メインでないウインドウの描画結果<P> {
    pub(super) 操作の並び: Vec<並べ方の操作<P>>,
    pub(super) 部品の様子: メインでないウインドウの部品の様子,
}

impl<M: Clone, P: パネルの識別子> メインでないウインドウの開き方<'_, M, P> {
    /// ビューポートを開いて中の枠を描く。中身が発した応答は引数へ積む。
    /// @external egui が1回の描画でこのウインドウを複数回実行すると、押したことと閉じる要求が見えるのは最初の回だけなので、並べ方の操作は全部の回の分を集める。
    pub(super) fn 開く(
        &self,
        eguiの本体: &egui::Context,
        発行した応答: &mut Vec<M>,
    ) -> メインでないウインドウの描画結果<P> {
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
        let mut 操作の並び = Vec::new();
        let mut 部品の様子 =
            メインでないウインドウの部品の様子::まだ描いていない(
                self.ウインドウ.番号(),
            );
        eguiの本体.show_viewport_immediate(識別子, 設定, |中の本体, 種類| match 種類 {
            // @external 重ねて描いたウインドウの部品は、メインのウインドウの部品なので、部品の様子を控えない。
            egui::ViewportClass::Embedded => {
                操作の並び.extend(self.重ねて描く(中の本体, 発行した応答));
            }
            egui::ViewportClass::Root
            | egui::ViewportClass::Deferred
            | egui::ViewportClass::Immediate => {
                入力の焦点を失ったウインドウのメニューを閉じる(中の本体);
                操作の並び.extend(self.ビューポートに描く(中の本体, 発行した応答));
                部品の様子 = 部品の様子.with描き終えた様子(中の本体);
            }
        });
        メインでないウインドウの描画結果 {
            操作の並び,
            部品の様子,
        }
    }

    fn 重ねる物を描く(&self, ui: &mut egui::Ui, 発行した応答: &mut Vec<M>) {
        for (番号, 子) in self.重ねる物list {
            if *番号 == self.ウインドウ.番号() {
                子.描画する(ui, 発行した応答);
            }
        }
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
            タブを足す候補: self.タブを足す候補,
            帯の指定: self.帯の指定.clone(),
            矩形の取り方,
            題の帯: メインのウインドウの題の帯::OSに任せる,
            描き手: self.描き手,
        }
    }

    fn ビューポートに描く(
        &self,
        eguiの本体: &egui::Context,
        発行した応答: &mut Vec<M>,
    ) -> Vec<並べ方の操作<P>> {
        let mut 操作list = egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(eguiの本体, |ui| {
                let (_, 操作list) = self
                    .描き方(ウインドウの矩形の取り方::ビューポートの全体)
                    .描く(ui, 発行した応答);
                self.重ねる物を描く(ui, 発行した応答);
                操作list
            })
            .inner;
        let 様子 = OSのウインドウの様子::from今のビューポート(eguiの本体);
        let 置き直し = 開いた後の置き直し::進める(
            eguiの本体,
            self.部品.eguiの識別子(),
            self.ウインドウ.番号(),
            &様子,
            self.ウインドウ.位置と大きさ().中の大きさ(),
        );
        match 置き直し {
            置き直しの結果::待機 => eguiの本体.request_repaint(),
            置き直しの結果::設定(命令) => {
                命令.送る(eguiの本体);
                eguiの本体.request_repaint();
            }
            置き直しの結果::通常の反映 {
                osのウインドウへ戻す中の大きさ,
            } => {
                if let Some(大きさ) = osのウインドウへ戻す中の大きさ {
                    eguiの本体
                        .send_viewport_cmd(egui::ViewportCommand::InnerSize(大きさ.eguiへ渡す値()));
                }
                操作list.extend(様子.to操作(self.ウインドウ, osのウインドウへ戻す中の大きさ));
            }
        }
        操作list
    }

    fn 重ねて描く(
        &self,
        eguiの本体: &egui::Context,
        発行した応答: &mut Vec<M>,
    ) -> Vec<並べ方の操作<P>> {
        let 番号 = self.ウインドウ.番号();
        let 位置と大きさ = self.ウインドウ.位置と大きさ();
        let mut 開いているか = true;
        let 描いた = egui::Window::new(self.中身.最初の枠の題名(self.ウインドウ.木()))
            .id(self.部品.eguiの識別子().with(("重ねたウインドウ", 番号)))
            .order(crate::layer::重なりの層::浮かぶウィンドウ.eguiへ渡す順位())
            .default_pos(位置と大きさ.外側の左上().eguiの位置へ渡す値())
            .default_size(位置と大きさ.中の大きさ().eguiへ渡す値())
            .open(&mut 開いているか)
            .show(eguiの本体, |ui| {
                let (_, 操作list) = self
                    .描き方(ウインドウの矩形の取り方::パネルを並べる領域)
                    .描く(ui, 発行した応答);
                self.重ねる物を描く(ui, 発行した応答);
                操作list
            });
        let mut 操作list = 描いた.and_then(|描いた| 描いた.inner).unwrap_or_default();
        if !開いているか {
            操作list.push(並べ方の操作::ウインドウを閉じる(番号));
        }
        操作list
    }
}
