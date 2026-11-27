//! 適用中の描き手。画面の全体か範囲に当てた部品の描き手を、egui の本体の一時記憶へ置き、部品が描くときに読む。
//! 一時記憶に置く形は、テーマが選ばれた項目の色などを置く形と同じである。

use std::sync::Arc;

use super::部品の描き手def::部品の描き手;

/// 適用中の描き手とは、egui の本体に当たっている部品の描き手のことである。当たっていなければ None を持つ。
/// egui の本体につき1つだけ置き、範囲を限って当てるときは、子を描くあいだだけ値を置き換えて描き終えたら戻す。
#[derive(Clone)]
pub(crate) struct 適用中の描き手(Option<Arc<dyn 部品の描き手>>);

impl 適用中の描き手 {
    fn 識別子() -> egui::Id {
        egui::Id::new("sengen_egui_部品の描き手")
    }

    /// 当たっている描き手を読む。当てていなければ None を返す。一時記憶を1回読むだけである。
    pub(crate) fn 読む(eguiの本体: &egui::Context) -> Option<Arc<dyn 部品の描き手>> {
        eguiの本体
            .data(|記憶域| 記憶域.get_temp::<Self>(Self::識別子()))
            .and_then(|適用中| 適用中.0)
    }

    /// 描き手を置く。None を置くと、描き手を当てていない状態になる。
    pub(crate) fn 置く(
        eguiの本体: &egui::Context, 描き手: Option<Arc<dyn 部品の描き手>>
    ) {
        eguiの本体.data_mut(|記憶域| 記憶域.insert_temp(Self::識別子(), Self(描き手)));
    }

    /// 描き手を置き換えて描き、描き終えたら元の描き手へ戻す。範囲を限って当てる付け足しが使う。
    pub(crate) fn 置き換えて描く<R>(
        eguiの本体: &egui::Context,
        描き手: Option<Arc<dyn 部品の描き手>>,
        描く: impl FnOnce() -> R,
    ) -> R {
        let 元の描き手 = Self::読む(eguiの本体);
        Self::置く(eguiの本体, 描き手);
        let 結果 = 描く();
        Self::置く(eguiの本体, 元の描き手);
        結果
    }
}

/// 部品の描き手を、egui の本体の画面の全体へ適用する。
/// 適用した後に描く部品のうち、描き手を呼ぶ部品は、egui の地と枠の代わりに、この描き手の図形を描く。
/// egui の本体につき1つだけ当たり、2回目に呼ぶと置き換わる。起動の部分で1回呼ぶ。
pub fn 部品の描き手を適用する(
    eguiの本体: &egui::Context,
    描き手: Arc<dyn 部品の描き手>,
) {
    適用中の描き手::置く(eguiの本体, Some(描き手));
}

/// 適用した部品の描き手を外す。外した後に描く部品は、egui が今までどおりに描く。
pub fn 部品の描き手を外す(eguiの本体: &egui::Context) {
    適用中の描き手::置く(eguiの本体, None);
}
