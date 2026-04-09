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

type VectorView<'a, T> = ArrayBase<ViewRepr<&'a T>, Dim<[usize; 1]>, T>;

type MutVectorView<'a, T> = ArrayBase<ViewRepr<&'a mut T>, Dim<[usize; 1]>, T>;

pub fn extract_matrix<T: Zero + Copy>(m: &MatrixView<T>) -> Matrix<T> {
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

pub fn extract_vector<T: Zero + Copy>(v: &VectorView<T>) -> Vec<T> {
    let len = v.shape()[0];
    let mut res = vec![T::zero(); len];
    for i in 0..len {
        res[i] = v[[i]]
    }
    res
}

// pub fn inject(m: &mut MutMatrixView<Fr>, src: Matrix<Fr>) {
//     let rows = m.shape()[0];
//     let cols = m.shape()[1];
//     for r in 0..rows {
//         for c in 0..cols {
//             m[[r, c]] = src[r][c];
//         }
//     }
// }

// pub fn transpose(m: &MatrixView<Fr>) -> Vec<Vec<Fr>> {
//     let rows = m.shape()[0];
//     let cols = m.shape()[1];
//     let mut res = matrix_zero(cols, rows);
//     for r in 0..rows {
//         for c in 0..cols {
//             res[c][r] = m[[r, c]];
//         }
//     }
//     res
// }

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

// Computes m^T * v
pub fn trans_mul_vec(m: &MatrixView<Fr>, v: &Vec<Fr>) -> Vec<Fr> {
    let rows = m.shape()[0];
    let cols = m.shape()[1];
    assert_eq!(rows, v.len());
    let mut res = vec![Fr::zero(); cols];
    for r in 0..cols {
        for c in 0..rows {
            res[r] += m[[c, r]] * v[c];
        }
    }
    res
}

pub fn mul_vec_view(m: &MatrixView<Fr>, v: &VectorView<Fr>) -> Vec<Fr> {
    let rows = m.shape()[0];
    let cols = m.shape()[1];
    assert_eq!(cols, v.len());
    let mut res = vec![Fr::zero(); rows];
    for r in 0..rows {
        for c in 0..cols {
            res[r] += m[[r, c]] * v[[c]];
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

pub fn mul_mat_g1_vec_msm(m: &MatrixView<G1>, v: &Vec<Fr>) -> Vec<G1> {
    let rows = m.shape()[0];
    let cols = m.shape()[1];
    assert_eq!(cols, v.len());
    let mut res = vec![G1::zero(); rows];
    for r in 0..rows {
        let mut bases = Vec::with_capacity(cols);
        for c in 0..cols {
            bases.push(m[[r, c]]);
        }
        res[r] = G1::msm(&bases, &v);
    }
    res
}

pub fn mul_assign_mat_g1_vec_msm(trgt: &mut MutVectorView<G1>, m: &MatrixView<G1>, v: &Vec<Fr>) {
    let rows = m.shape()[0];
    let cols = m.shape()[1];
    assert_eq!(cols, v.len());
    assert_eq!(rows, trgt.shape()[0]);
    for r in 0..rows {
        let mut bases = Vec::with_capacity(cols);
        for c in 0..cols {
            bases.push(m[[r, c]]);
        }
        trgt[r] = G1::msm(&bases, &v);
    }
}

pub fn mul_mat_g2_vec_msm(m: &MatrixView<G2>, v: &Vec<Fr>) -> Vec<G2> {
    let rows = m.shape()[0];
    let cols = m.shape()[1];
    assert_eq!(cols, v.len());
    let mut res = vec![G2::zero(); rows];
    for r in 0..rows {
        let mut bases = Vec::with_capacity(cols);
        for c in 0..cols {
            bases.push(m[[r, c]]);
        }
        res[r] = G2::msm(&bases, &v);
    }
    res
}

pub fn add_assign_fr(lhs: &mut MutMatrixView<Fr>, rhs: &MatrixView<Fr>) {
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

pub fn add_assign_vec_fr(lhs: &mut MutVectorView<Fr>, rhs: &Vec<Fr>) {
    let lhs_len = lhs.shape()[0];
    let rhs_len = rhs.len();
    assert_eq!(lhs_len, rhs_len);
    for i in 0..lhs_len {
        lhs[[i]] += rhs[i];
    }
}

pub fn add_assign_vec_g1(lhs: &mut MutVectorView<G1>, rhs: &Vec<G1>) {
    let lhs_len = lhs.shape()[0];
    let rhs_len = rhs.len();
    assert_eq!(lhs_len, rhs_len);
    for i in 0..lhs_len {
        lhs[[i]] += rhs[i];
    }
}

pub fn add_assign_vec_g2_from_view(lhs: &mut Vec<G2>, rhs: &VectorView<G2>) {
    let lhs_len = lhs.len();
    let rhs_len = rhs.shape()[0];
    assert_eq!(lhs_len, rhs_len);
    for i in 0..lhs_len {
        lhs[i] += rhs[[i]];
    }
}

pub fn add_assign_vec_g2(lhs: &mut MutVectorView<G2>, rhs: &Vec<G2>) {
    let lhs_len = lhs.shape()[0];
    let rhs_len = rhs.len();
    assert_eq!(lhs_len, rhs_len);
    for i in 0..lhs_len {
        lhs[[i]] += rhs[i];
    }
}

pub fn add_assign_views_g2(lhs: &mut MutVectorView<G2>, rhs: &VectorView<G2>) {
    let lhs_len = lhs.shape()[0];
    let rhs_len = rhs.shape()[0];
    assert_eq!(lhs_len, rhs_len);
    for i in 0..lhs_len {
        lhs[[i]] += rhs[[i]];
    }
}

pub fn mul_assign_vec_fr(trgt: &mut MutVectorView<Fr>, lhs: &MatrixView<Fr>, rhs: &Vec<Fr>) {
    let trgt_rows = trgt.shape()[0];
    let lhs_rows = lhs.shape()[0];
    let lhs_cols = lhs.shape()[1];
    let rhs_rows = rhs.len();
    assert_eq!(lhs_rows, trgt_rows);
    assert_eq!(lhs_cols, rhs_rows);
    for r in 0..lhs_rows {
        for c in 0..lhs_cols {
            trgt[[r]] += lhs[[r, c]] * rhs[c];
        }
    }
}

pub fn mul_assign_mat_fr(trgt: &mut MutMatrixView<Fr>, lhs: &MatrixView<Fr>, rhs: &MatrixView<Fr>) {
    let trgt_rows = trgt.shape()[0];
    let trgt_cols = trgt.shape()[1];
    let lhs_rows = lhs.shape()[0];
    let lhs_cols = lhs.shape()[1];
    let rhs_rows = rhs.shape()[0];
    let rhs_cols = rhs.shape()[1];
    assert_eq!(lhs_rows, trgt_rows);
    assert_eq!(rhs_cols, trgt_cols);
    assert_eq!(lhs_cols, rhs_rows);
    for r in 0..lhs_rows {
        for c in 0..rhs_cols {
            for k in 0..lhs_cols {
                trgt[[r, c]] += lhs[[r, k]] * rhs[[k, c]];
            }
        }
    }
}

pub fn add_assign_g1(lhs: &mut MutMatrixView<G1>, rhs: &MatrixView<G1>) {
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

// Computes z = (y^T | x^T) * m
pub fn transpose_hcat_mul_assign(
    z: &mut MutMatrixView<Fr>,
    y: &MatrixView<Fr>,
    x: &MatrixView<Fr>,
    m: &MatrixView<Fr>,
) {
    let z_rows = z.shape()[0];
    let z_cols = z.shape()[1];
    let y_rows = y.shape()[0];
    let y_cols = y.shape()[1];
    let x_rows = x.shape()[0];
    let x_cols = x.shape()[1];
    let m_rows = m.shape()[0];
    let m_cols = m.shape()[1];
    assert_eq!(y_cols, x_cols);
    assert_eq!(m_rows, x_rows + y_rows);
    assert_eq!(z_rows, y_cols);
    assert_eq!(z_cols, m_cols);
    for i in 0..y_cols {
        for j in 0..m_cols {
            for k1 in 0..y_rows {
                // indices to y are flipped for implicit transpose
                z[[i, j]] += y[[k1, i]] * m[[k1, j]];
            }
            for k2 in 0..x_rows {
                // indices to x are flipped for implicit transpose
                z[[i, j]] += x[[k2, i]] * m[[y_rows + k2, j]];
            }
        }
    }
}

// Computes z = (y^T | x^T) * m
pub fn transpose_hcat_vec_mul(y: &Vec<Fr>, x: &Vec<Fr>, m: &MatrixView<Fr>) -> Vec<Fr> {
    let y_len = y.len();
    let x_len = x.len();
    let m_rows = m.shape()[0];
    let m_cols = m.shape()[1];
    assert_eq!(m_rows, x_len + y_len);
    let mut res = vec![Fr::zero(); m_cols];
    for j in 0..m_cols {
        for k1 in 0..y_len {
            // indices to y are flipped for implicit transpose
            res[j] += y[k1] * m[[k1, j]];
        }
        for k2 in 0..x_len {
            // indices to x are flipped for implicit transpose
            res[j] += x[k2] * m[[y_len + k2, j]];
        }
    }
    res
}
