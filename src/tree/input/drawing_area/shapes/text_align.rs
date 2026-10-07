//! 文字の寄せ。図の文字の箱のどこを図の点に合わせるかの区別であり、egui の寄せへ写す。

/// 文字の寄せとは、文字の箱のどこを図の点に合わせるかの区別のことである。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum 文字の寄せ {
    /// 箱の左上を点に合わせる。
    左上,
    /// 箱の上の辺の中央を点に合わせる。
    上の中央,
    /// 箱の右上を点に合わせる。
    右上,
    /// 箱の左の辺の中央を点に合わせる。
    左の中央,
    /// 箱の中央を点に合わせる。
    中央,
    /// 箱の右の辺の中央を点に合わせる。
    右の中央,
    /// 箱の左下を点に合わせる。
    左下,
    /// 箱の下の辺の中央を点に合わせる。点の真上に書くときに使う。
    下の中央,
    /// 箱の右下を点に合わせる。
    右下,
}

impl 文字の寄せ {
    pub(super) fn eguiへ渡す値(self) -> egui::Align2 {
        match self {
            Self::左上 => egui::Align2::LEFT_TOP,
            Self::上の中央 => egui::Align2::CENTER_TOP,
            Self::右上 => egui::Align2::RIGHT_TOP,
            Self::左の中央 => egui::Align2::LEFT_CENTER,
            Self::中央 => egui::Align2::CENTER_CENTER,
            Self::右の中央 => egui::Align2::RIGHT_CENTER,
            Self::左下 => egui::Align2::LEFT_BOTTOM,
            Self::下の中央 => egui::Align2::CENTER_BOTTOM,
            Self::右下 => egui::Align2::RIGHT_BOTTOM,
        }
    }
}
