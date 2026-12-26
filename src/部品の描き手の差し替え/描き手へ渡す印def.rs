//! 描き手へ渡す印。部品に付けた、利用する側の型の値である。
//! SengenEgui は値の中身を読まない。値の型で、当たっている `印ごとの描き手` を探し、値をそのまま渡す。

use std::any::{Any, TypeId};

/// 描き手へ渡す印とは、部品に付けた、利用する側の型の値を指すもののことである。
/// 値は `'static` の参照で持つので、部品を組むたびの確保は無い。
#[derive(Clone, Copy)]
pub(crate) struct 描き手へ渡す印 {
    値: &'static (dyn Any + Send + Sync),
}

impl 描き手へ渡す印 {
    pub(crate) fn from値<T: Any + Send + Sync>(値: &'static T) -> Self {
        Self { 値 }
    }

    /// 印の値の型。参照先を型ごとに探すために使う。
    pub(crate) fn 値の型(self) -> TypeId {
        (*self.値).type_id()
    }

    pub(crate) fn 値(self) -> &'static (dyn Any + Send + Sync) {
        self.値
    }
}
