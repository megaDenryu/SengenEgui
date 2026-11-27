//! 場所を取る手順と図形を入れる手順。部品が描き手を呼ぶ形は2段である。
//! 1段目の「場所を取る」は、描き手が当たっていれば `Shape::Noop` で場所を取って返す。
//! 2段目の「図形を入れる」は、取った場所へ描き手の図形を入れる。
//! 普通の部品は、部品を足す前に1段目、反応を得た後に2段目を呼ぶ。egui の部品の文字が描き手の図形より後に描かれるよう、
//! 場所は部品を足す前に取る。モーダルとウィンドウは、自分の層の閉包の最初で1段目を呼び、`show` から戻って枠の矩形が分かった後に2段目を呼ぶ。

use std::sync::Arc;

use super::指定された面def::指定された面;
use super::適用中の描き手def::適用中の描き手;
use super::部品の描き手def::部品の描き手;
use super::部品の状態def::部品の状態;
use super::部品の種類def::部品の種類;
use super::部品を描く材料def::部品を描く材料;
use crate::eguiの図形;
use crate::measure::拡大率;

/// 取った場所とは、描き手が当たっている部品が、部品を足す前に取った、描き手の図形を入れる場所のことである。
/// 取った時点の描き手・描く層の筆・見た目を持ち、2段目で描き手へ渡す。
pub(crate) struct 取った場所 {
    描き手: Arc<dyn 部品の描き手>,
    筆: egui::Painter,
    場所: egui::layers::ShapeIdx,
    様式: Arc<egui::Style>,
    拡大率: 拡大率,
}

impl 取った場所 {
    /// 1段目。描き手が当たっていれば、部品を足す前に場所を取って返す。当たっていなければ None を返す。
    /// 図形は、その Ui の切り抜きで切り抜く。
    pub(crate) fn 取る(ui: &egui::Ui) -> Option<Self> {
        let 描き手 = 適用中の描き手::読む(ui.ctx())?;
        Some(Self::組む(ui, 描き手, ui.painter().clone()))
    }

    /// 1段目。図形を、その Ui の切り抜きでなく画面の全体で切り抜く。
    /// モーダルとウィンドウのように、閉包の Ui の外側（枠の余白と輪郭）まで描く部品が使う。
    pub(crate) fn 画面の全体の切り抜きで取る(ui: &egui::Ui) -> Option<Self> {
        let 描き手 = 適用中の描き手::読む(ui.ctx())?;
        let 画面の全体 = ui.ctx().screen_rect();
        let 筆 = ui.painter().clone().with_clip_rect(画面の全体);
        Some(Self::組む(ui, 描き手, 筆))
    }

    // 筆に Noop を足して場所を取り、描き手・見た目・拡大率と一緒に持つ。
    fn 組む(ui: &egui::Ui, 描き手: Arc<dyn 部品の描き手>, 筆: egui::Painter) -> Self {
        let 場所 = 筆.add(eguiの図形::Noop);
        Self {
            描き手,
            筆,
            場所,
            様式: ui.style().clone(),
            拡大率: 拡大率::範囲外なら等倍にして生成する(
                ui.ctx().pixels_per_point(),
            ),
        }
    }

    /// 2段目。取った場所へ、描き手が描いた図形を入れる。
    /// 材料の見た目は、場所を取った時点の見た目であり、部品の地と枠を消す前の値である。
    pub(crate) fn 図形を入れる(
        self,
        種類: 部品の種類<'_>,
        矩形: egui::Rect,
        状態: 部品の状態,
        指定された面: 指定された面,
    ) {
        let 材料 = 部品を描く材料::組む(
            種類,
            矩形,
            状態,
            &self.様式.visuals,
            self.拡大率,
            指定された面,
        );
        let mut 図形一覧 = Vec::new();
        self.描き手.地と輪郭を描く(&材料, &mut 図形一覧);
        self.筆.set(self.場所, eguiの図形::Vec(図形一覧));
    }
}
