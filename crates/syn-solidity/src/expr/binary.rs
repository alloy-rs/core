use crate::{Expr, Spanned, utils::ParseNested};
use proc_macro2::Span;
use syn::{
    Result,
    parse::{Parse, ParseStream},
};

/// A binary operation: `a + b`, `a += b`.
#[derive(Clone, Debug)]
pub struct ExprBinary {
    pub left: Box<Expr>,
    pub op: BinOp,
    pub right: Box<Expr>,
}

impl ParseNested for ExprBinary {
    fn parse_nested(expr: Box<Expr>, input: ParseStream<'_>) -> Result<Self> {
        let op = input.parse::<BinOp>()?;
        let mut min_precedence = op.precedence();
        // Everything but `**` and assignments is left-associative.
        if min_precedence > 0 && !matches!(op, BinOp::Pow(..)) {
            min_precedence += 1;
        }
        let right = Expr::parse_with_precedence(input, min_precedence)?;
        Ok(Self { left: expr, op, right: Box::new(right) })
    }
}

derive_parse!(ExprBinary);

impl Spanned for ExprBinary {
    fn span(&self) -> Span {
        let span = self.left.span();
        span.join(self.right.span()).unwrap_or(span)
    }

    fn set_span(&mut self, span: Span) {
        self.left.set_span(span);
        self.right.set_span(span);
    }
}

op_enum! {
    /// A binary operator: `+`, `+=`, `&`.
    pub enum BinOp {
        Le(<=),
        Ge(>=),
        Eq(==),
        Neq(!=),
        Or(||),
        And(&&),

        Assign(=),
        AddAssign(+=),
        SubAssign(-=),
        MulAssign(*=),
        DivAssign(/=),
        RemAssign(%=),
        BitAndAssign(&=),
        BitOrAssign(|=),
        BitXorAssign(^=),
        SarAssign(>>>=) peek3,
        ShlAssign(<<=),
        ShrAssign(>>=),

        Sar(>>>) peek3,
        Shr(>>),
        Shl(<<),
        BitAnd(&),
        BitOr(|),
        BitXor(^),

        Lt(<),
        Gt(>),

        Add(+),
        Sub(-),
        Pow(**) peek2,
        Mul(*),
        Div(/),
        Rem(%),
    }
}

impl BinOp {
    /// How tightly the operator binds. Assignments and the ternary operator are 0.
    ///
    /// See <https://docs.soliditylang.org/en/latest/cheatsheet.html#order-of-precedence-of-operators>.
    pub(crate) const fn precedence(self) -> u8 {
        match self {
            Self::Assign(..)
            | Self::AddAssign(..)
            | Self::SubAssign(..)
            | Self::MulAssign(..)
            | Self::DivAssign(..)
            | Self::RemAssign(..)
            | Self::BitAndAssign(..)
            | Self::BitOrAssign(..)
            | Self::BitXorAssign(..)
            | Self::SarAssign(..)
            | Self::ShlAssign(..)
            | Self::ShrAssign(..) => 0,
            Self::Or(..) => 1,
            Self::And(..) => 2,
            Self::Eq(..) | Self::Neq(..) => 3,
            Self::Lt(..) | Self::Gt(..) | Self::Le(..) | Self::Ge(..) => 4,
            Self::BitOr(..) => 5,
            Self::BitXor(..) => 6,
            Self::BitAnd(..) => 7,
            Self::Shl(..) | Self::Shr(..) | Self::Sar(..) => 8,
            Self::Add(..) | Self::Sub(..) => 9,
            Self::Mul(..) | Self::Div(..) | Self::Rem(..) => 10,
            Self::Pow(..) => 11,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn precedence() {
        #[track_caller]
        fn parse(s: &str) -> Expr {
            syn::parse_str(s).unwrap()
        }

        let Expr::Binary(e) = parse("-a[0] + b") else { panic!() };
        assert!(matches!(*e.left, Expr::Unary(_)));

        let Expr::Ternary(e) = parse("a == b ? c : d + 1") else { panic!() };
        assert!(matches!((&*e.cond, &*e.if_false), (Expr::Binary(_), Expr::Binary(_))));

        let Expr::Binary(e) = parse("a = b += c || d") else { panic!() };
        assert_eq!(e.op.as_str(), "=");
        let Expr::Binary(e) = *e.right else { panic!() };
        assert_eq!(e.op.as_str(), "+=");
    }
}
