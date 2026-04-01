pub use ndarray::*;

use crate::curve::*;

// old typedef from original scheme implementations
type Matrix<T> = Vec<Vec<T>>;
//type Vector<T> = Vec<T>;

fn matrix_zero<T: Zero + Copy>(rows: usize, cols: usize) -> Matrix<T> {
    vec![vec![T::zero(); cols]; rows]
}

type MatrixView<'a, T> = ArrayBase<ViewRepr<&'a T>, Dim<[usize; 2]>, T>;

type MutMatrixView<'a, T> = ArrayBase<ViewRepr<&'a mut T>, Dim<[usize; 2]>, T>;

pub fn extract<T: Zero + Copy>(m: &MatrixView<T>) -> Matrix<T> {
    let rows = m.shape()[0];
    let cols = m.shape()[1];
    let mut res = matrix_zero(rows, cols);
    for r in 0..rows {
        for c in 0..cols {
            res[r][c] = m[[r, c]];
        }
    }
    res
}

pub fn inject(m: &mut MutMatrixView<Fr>, src: Matrix<Fr>) {
    let rows = m.shape()[0];
    let cols = m.shape()[1];
    for r in 0..rows {
        for c in 0..cols {
            m[[r, c]] = src[r][c];
        }
    }
}

pub fn transpose(m: &MatrixView<Fr>) -> Vec<Vec<Fr>> {
    let rows = m.shape()[0];
    let cols = m.shape()[1];
    let mut res = matrix_zero(cols, rows);
    for r in 0..rows {
        for c in 0..cols {
            res[c][r] = m[[r, c]];
        }
    }
    res
}

pub fn mul_vec(m: &MatrixView<Fr>, v: &Vec<Fr>) -> Vec<Fr> {
    let rows = m.shape()[0];
    let cols = m.shape()[1];
    assert_eq!(cols, v.len());
    let mut res = vec![Fr::zero(); rows];
    for r in 0..rows {
        for c in 0..cols {
            res[r] += m[[r, c]] * v[c];
        }
    }
    res
}

pub fn mul_mat_vec_g2_msm(m: &MatrixView<Fr>, v: &Vec<G2>) -> Vec<G2> {
    let rows = m.shape()[0];
    let cols = m.shape()[1];
    assert_eq!(cols, v.len());
    let mut res = vec![G2::zero(); rows];
    for r in 0..rows {
        let mut scalars = Vec::with_capacity(cols);
        for c in 0..cols {
            scalars.push(m[[r, c]]);
        }
        res[r] = G2::msm(&v, &scalars);
    }
    res
}

pub fn add_assign(lhs: &mut MutMatrixView<Fr>, rhs: &MatrixView<Fr>) {
    let lhs_rows = lhs.shape()[0];
    let lhs_cols = lhs.shape()[1];
    let rhs_rows = rhs.shape()[0];
    let rhs_cols = rhs.shape()[1];
    assert_eq!(lhs_rows, rhs_rows);
    assert_eq!(lhs_cols, rhs_cols);
    for r in 0..lhs_rows {
        for c in 0..lhs_cols {
            lhs[[r, c]] += rhs[[r, c]];
        }
    }
}
