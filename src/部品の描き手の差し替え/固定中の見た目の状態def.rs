//! 固定中の見た目の状態。範囲を限って固定している部品の見た目の状態を、egui の本体の一時記憶へ保存し、部品の状態を作るときに読む。
//! 一時記憶へ保存する仕組みは、適用中の描き手と同じである。

use super::部品の見た目の状態kinddef::部品の見た目の状態Kind;
use super::面を消す::見た目を変えて描く;

/// 固定中の見た目の状態とは、egui の本体の中で、いま範囲を限って固定している部品の見た目の状態のことである。固定していなければ None を持つ。
/// egui の本体につき1つだけ保存し、固定する付け足しが子を描くあいだだけ置き換えて、描き終えたら戻す。
#[derive(Clone, Copy)]
pub(crate) struct 固定中の見た目の状態(Option<部品の見た目の状態Kind>);

impl 固定中の見た目の状態 {
    fn 識別子() -> egui::Id {
        egui::Id::new("sengen_egui_固定中の見た目の状態")
    }

    /// 固定している状態を読む。固定していなければ None を返す。一時記憶を1回読むだけである。
    pub(crate) fn read固定(
        eguiの本体: &egui::Context,
    ) -> Option<部品の見た目の状態Kind> {
        eguiの本体
            .data(|記憶域| 記憶域.get_temp::<Self>(Self::識別子()))
            .and_then(|固定中| 固定中.0)
    }

    fn set固定(eguiの本体: &egui::Context, 状態: Option<部品の見た目の状態Kind>) {
        eguiの本体.data_mut(|記憶域| 記憶域.insert_temp(Self::識別子(), Self(状態)));
    }

    /// 部品ごとの装飾が見た目の `widgets` の行を書き換えた後に、固定している状態の入れ替えを当て直す。固定していなければ何もしない。
    /// 範囲の外側で行を揃えた後に、部品の装飾がホバーの面などを書き換えると、固定した状態の行が装飾の色にならないためである。
    pub(crate) fn apply見た目の表の入れ替えの当て直し(
        eguiの本体: &egui::Context,
        見た目: &mut egui::Visuals,
    ) {
        if let Some(状態) = Self::read固定(eguiの本体) {
            状態.apply見た目の表の入れ替え(見た目);
        }
    }

    /// 入力中を固定しているときだけ、文字入力の枠の線をフォーカスがあるときの線に揃えて描く。固定していなければ、そのまま描く。
    /// 文字入力は、egui がフォーカスの有無で枠の線を選ぶため、状態の行の入れ替えだけでは入力中の枠の線にならない。
    pub(crate) fn 文字入力の枠の線を当てて描く<R>(
        ui: &mut egui::Ui,
        描く: impl FnOnce(&mut egui::Ui) -> R,
    ) -> R {
        match Self::read固定(ui.ctx()) {
            Some(状態) if 状態.入力中を真にするか() => {
                見た目を変えて描く(ui, |見た目| 状態.apply文字入力の枠の線(見た目), 描く)
            }
            _ => 描く(ui),
        }
    }
}

/// 固定の置き換えとは、子を描くあいだだけ、egui の本体で固定している状態を置き換え、値が捨てられるときに元の状態へ戻す守りのことである。
/// 値を持つあいだだけ置き換わるため、子の描画が途中で抜けても元へ戻る。範囲を抜けたら前の値へ戻り、入れ子の見た目は約束しない。
#[must_use = "捨てると、置き換えがすぐ元へ戻る"]
pub(crate) struct 固定の置き換え {
    eguiの本体: egui::Context,
    元の状態: Option<部品の見た目の状態Kind>,
}

impl 固定の置き換え {
    /// 固定している状態を置き換え、元の状態を覚える。値を捨てると元へ戻る。
    pub(crate) fn from置き換える状態(
        eguiの本体: &egui::Context,
        状態: Option<部品の見た目の状態Kind>,
    ) -> Self {
        let 元の状態 = 固定中の見た目の状態::read固定(eguiの本体);
        固定中の見た目の状態::set固定(eguiの本体, 状態);
        Self {
            eguiの本体: eguiの本体.clone(),
            元の状態,
        }
    }
}

impl Drop for 固定の置き換え {
    fn drop(&mut self) {
        固定中の見た目の状態::set固定(&self.eguiの本体, self.元の状態);
    }
}
