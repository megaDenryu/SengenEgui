/// 値の範囲とは、数の部品が操作で選ばせる値の下限と上限の組のことである。
/// @contract 下限は上限以下である。始めが終わりより大きい範囲を渡されたら、入れ替えて持つ(egui 0.32.3 の `DragValue` と同じ扱い)。
pub(super) struct 値の範囲<数> {
    下限: 数,
    上限: 数,
}

impl<数: egui::emath::Numeric> 値の範囲<数> {
    pub(super) fn from始めと終わり(範囲: &std::ops::RangeInclusive<数>) -> Self {
        let (始め, 終わり) = (*範囲.start(), *範囲.end());
        if 始め <= 終わり {
            Self {
                下限: 始め,
                上限: 終わり,
            }
        } else {
            Self {
                下限: 終わり,
                上限: 始め,
            }
        }
    }

    /// @contract 数でない値(NaN)は入らない。
    pub(super) fn 入るか(&self, 値: 数) -> bool {
        self.下限 <= 値 && 値 <= self.上限
    }

    pub(super) fn calc収めた値(&self, 値: 数) -> 数 {
        if 値 < self.下限 {
            self.下限
        } else if 値 > self.上限 {
            self.上限
        } else {
            値
        }
    }
}
