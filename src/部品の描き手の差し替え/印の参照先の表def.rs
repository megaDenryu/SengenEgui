//! 印の参照先の表。範囲に当てた `印ごとの描き手` を、印の型ごとに持つ。
//! egui の本体の一時記憶へ保存し、印の付いた部品が描くときと、大きさの見積もりで読む。

use std::any::{Any, TypeId};
use std::collections::BTreeMap;
use std::sync::Arc;

use super::印ごとの描き手def::印ごとの描き手;
use super::描き手へ渡す印def::描き手へ渡す印;
use super::部品の描き手def::部品の描き手;

type 印の値の参照 = Arc<
    dyn Fn(&(dyn Any + Send + Sync)) -> Option<Arc<dyn 部品の描き手>>
        + Send
        + Sync,
>;

/// 印の型ごとの参照先とは、1つの印の型と、その型の値から描き手を答える参照の組のことである。型を消して、付け足しの木と表に持つ。
#[derive(Clone)]
pub(crate) struct 印の型ごとの参照先 {
    印の型: TypeId,
    参照: 印の値の参照,
}

impl 印の型ごとの参照先 {
    pub(crate) fn from印ごとの描き手<T: Any + Send + Sync>(
        描き手: Arc<dyn 印ごとの描き手<T>>
    ) -> Self {
        Self {
            印の型: TypeId::of::<T>(),
            参照: Arc::new(move |値: &(dyn Any + Send + Sync)| {
                値.downcast_ref::<T>().map(|値| 描き手.描き手(値))
            }),
        }
    }
}

/// 印の参照先の表とは、印の型ごとの参照先を集めた表のことである。当てていなければ空である。
#[derive(Clone, Default)]
pub(crate) struct 印の参照先の表(Arc<BTreeMap<TypeId, 印の値の参照>>);

impl 印の参照先の表 {
    fn 識別子() -> egui::Id {
        egui::Id::new("sengen_egui_印の参照先の表")
    }

    /// 参照先を足した表を返す。同じ印の型の参照先があれば、内側で当てたものに置き換える。
    #[must_use]
    pub(crate) fn with参照先(&self, 参照先: &印の型ごとの参照先) -> Self {
        let mut 表 = BTreeMap::clone(&self.0);
        表.insert(参照先.印の型, Arc::clone(&参照先.参照));
        Self(Arc::new(表))
    }

    /// 印の型の参照先が当たっていれば、印の値に当たる描き手を返す。当たっていなければ None を返す。
    pub(crate) fn find描き手(
        &self, 印: 描き手へ渡す印
    ) -> Option<Arc<dyn 部品の描き手>> {
        self.0
            .get(&印.値の型())
            .and_then(|参照| 参照(印.値()))
    }

    /// 当たっている表を読む。当てていなければ空の表を返す。一時記憶を1回読むだけである。
    pub(crate) fn read(eguiの本体: &egui::Context) -> Self {
        eguiの本体
            .data(|記憶域| 記憶域.get_temp::<Self>(Self::識別子()))
            .unwrap_or_default()
    }

    fn set(eguiの本体: &egui::Context, 表: Self) {
        eguiの本体.data_mut(|記憶域| 記憶域.insert_temp(Self::識別子(), 表));
    }
}

/// 印の参照先の置き換えとは、子を描くあいだだけ参照先を表へ足し、値が捨てられるときに元の表へ戻す守りのことである。
#[must_use = "捨てると、置き換えがすぐ元へ戻る"]
pub(crate) struct 印の参照先の置き換え {
    eguiの本体: egui::Context,
    元の表: 印の参照先の表,
}

impl 印の参照先の置き換え {
    pub(crate) fn from足す参照先(
        eguiの本体: &egui::Context,
        参照先: &印の型ごとの参照先,
    ) -> Self {
        let 元の表 = 印の参照先の表::read(eguiの本体);
        印の参照先の表::set(eguiの本体, 元の表.with参照先(参照先));
        Self {
            eguiの本体: eguiの本体.clone(),
            元の表,
        }
    }
}

impl Drop for 印の参照先の置き換え {
    fn drop(&mut self) {
        印の参照先の表::set(&self.eguiの本体, std::mem::take(&mut self.元の表));
    }
}
