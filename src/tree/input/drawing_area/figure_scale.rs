//! 図の単位あたりの論理画素。二次元の視点の拡大の度合いであり、図の座標の長さ1が欄の上で何論理画素になるかである。
//! 見下ろし図なら1メートルあたりの論理画素である。0 以下と非有限の値は作れない。

use std::ops::RangeInclusive;

/// 図の単位あたりの論理画素とは、図の座標の長さ1を欄の上で描く論理画素の長さのことである。正の有限な値である。
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct 図の単位あたりの論理画素(f64);

/// 図の単位あたりの論理画素の不正とは、図の単位あたりの論理画素として受け取れない数値の区別のことである。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum 図の単位あたりの論理画素の不正 {
    /// 0 以下の値を渡した。
    正でない(f64),
    /// NaN や無限大のように有限でない値を渡した。
    有限でない,
}

impl 図の単位あたりの論理画素 {
    /// 図の長さ1を1論理画素で描く倍率。
    pub const 等倍: Self = Self(1.0);

    /// 正の有限な値から作る。範囲外なら理由を返す。
    pub const fn 生成する(
        値: f64,
    ) -> Result<Self, 図の単位あたりの論理画素の不正> {
        if !値.is_finite() {
            return Err(図の単位あたりの論理画素の不正::有限でない);
        }
        if 値 <= 0.0 {
            return Err(図の単位あたりの論理画素の不正::正でない(
                値,
            ));
        }
        Ok(Self(値))
    }

    /// 利用する側のドメインが倍精度で計算するための値。
    pub const fn 倍精度の小数にする(self) -> f64 {
        self.0
    }

    /// 渡した範囲の下限と上限の間へ収めた値を返す。上限が下限より小さい範囲では下限を優先する。
    pub fn 範囲へ収める(self, 範囲: &RangeInclusive<Self>) -> Self {
        Self(self.0.min(範囲.end().0).max(範囲.start().0))
    }

    // 正の有限な比を掛ける。掛けた結果が有限でなくなるほど大きければ、元の値を返す。
    pub(super) fn 比を掛ける(self, 比: f64) -> Self {
        Self::生成する(self.0 * 比).unwrap_or(self)
    }
}
