mod common;
pub use common::*;

use ibe_schemes::idealized::a_lostw::ALOSTW;

#[test]
fn alost_w_auto_gen_test_1() {
    let scheme = ALOSTW::new();
    test_hibe_decrypt_ok(scheme, "Za", "Za");
}

#[test]
fn alost_w_auto_gen_test_2() {
    let scheme = ALOSTW::new();
    test_hibe_decrypt_ok(scheme, "vx", "vx.z4");
}

#[test]
fn alost_w_auto_gen_test_3() {
    let scheme = ALOSTW::new();
    test_hibe_decrypt_ok(scheme, "Le.ty", "Le.ty");
}

#[test]
fn alost_w_auto_gen_test_4() {
    let scheme = ALOSTW::new();
    test_hibe_decrypt_ok(scheme, "Wh", "Wh.t4.z7.xF.tx");
}

#[test]
fn alost_w_auto_gen_test_5() {
    let scheme = ALOSTW::new();
    test_hibe_decrypt_ok(scheme, "xu.UO", "xu.UO.rd.uZ.Tk");
}

#[test]
fn alost_w_auto_gen_test_6() {
    let scheme = ALOSTW::new();
    test_hibe_decrypt_ok(scheme, "Bv.al.zk", "Bv.al.zk.26.xb");
}

#[test]
fn alost_w_auto_gen_test_7() {
    let scheme = ALOSTW::new();
    test_hibe_decrypt_ok(scheme, "WX.mr.oy.8i", "WX.mr.oy.8i.RL");
}

#[test]
fn alost_w_auto_gen_test_8() {
    let scheme = ALOSTW::new();
    test_hibe_decrypt_ok(scheme, "Dc.IE.Lh.Vf.VM", "Dc.IE.Lh.Vf.VM");
}

#[test]
fn alost_w_auto_gen_test_9() {
    let scheme = ALOSTW::new();
    test_hibe_decrypt_ok(scheme, "pY", "pY.pS.6U.Fm.tf.i8.rk.vf");
}

#[test]
fn alost_w_auto_gen_test_10() {
    let scheme = ALOSTW::new();
    test_hibe_decrypt_ok(scheme, "81.Ky", "81.Ky.Nm.iS.Ro.Kt.Q7.ww");
}

#[test]
fn alost_w_auto_gen_test_11() {
    let scheme = ALOSTW::new();
    test_hibe_decrypt_ok(scheme, "cA.Wh.YM.zw", "cA.Wh.YM.zw.MG.s7.iT.e7");
}

#[test]
fn alost_w_auto_gen_test_12() {
    let scheme = ALOSTW::new();
    test_hibe_decrypt_ok(scheme, "xc.Id.1B.1U.Ps.Ny", "xc.Id.1B.1U.Ps.Ny.Ki.er");
}

#[test]
fn alost_w_auto_gen_test_13() {
    let scheme = ALOSTW::new();
    test_hibe_decrypt_ok(scheme, "ga.ct.CH.3v.8s.Dr.mp", "ga.ct.CH.3v.8s.Dr.mp.tU");
}

#[test]
fn alost_w_auto_gen_test_14() {
    let scheme = ALOSTW::new();
    test_hibe_decrypt_ok(scheme, "ft.YZ.9M.UL.Ky.7M.cY.qh", "ft.YZ.9M.UL.Ky.7M.cY.qh");
}

#[test]
fn alost_w_auto_gen_test_15() {
    let scheme = ALOSTW::new();
    test_hibe_decrypt_ok(scheme, "LA", "LA.cQ.HN.Dc.xM.PZ.ie.sp.ZS.Nc");
}

#[test]
fn alost_w_auto_gen_test_16() {
    let scheme = ALOSTW::new();
    test_hibe_decrypt_ok(scheme, "eY.MJ", "eY.MJ.v6.TO.Ba.47.Gv.Ta.h6.C4");
}

#[test]
fn alost_w_auto_gen_test_17() {
    let scheme = ALOSTW::new();
    test_hibe_decrypt_ok(scheme, "Q3.KB.ni.T9.EA", "Q3.KB.ni.T9.EA.8g.6S.cC.1i.SZ");
}

#[test]
fn alost_w_auto_gen_test_18() {
    let scheme = ALOSTW::new();
    test_hibe_decrypt_ok(
        scheme,
        "mo.NQ.Md.iW.dH.9n.4n",
        "mo.NQ.Md.iW.dH.9n.4n.JU.D3.m9",
    );
}

#[test]
fn alost_w_auto_gen_test_19() {
    let scheme = ALOSTW::new();
    test_hibe_decrypt_ok(
        scheme,
        "o6.d7.50.cy.jx.kb.ij.54",
        "o6.d7.50.cy.jx.kb.ij.54.Zu.Tg",
    );
}

#[test]
fn alost_w_auto_gen_test_20() {
    let scheme = ALOSTW::new();
    test_hibe_decrypt_ok(
        scheme,
        "O8.bF.3h.WI.0S.pE.Ep.5h.rU",
        "O8.bF.3h.WI.0S.pE.Ep.5h.rU.Xn",
    );
}

#[test]
fn alost_w_auto_gen_test_21() {
    let scheme = ALOSTW::new();
    test_hibe_decrypt_ok(
        scheme,
        "gs.Ha.Wy.MG.kQ.ao.LB.Oc.xJ.WT",
        "gs.Ha.Wy.MG.kQ.ao.LB.Oc.xJ.WT",
    );
}

#[test]
fn alost_w_auto_gen_test_22() {
    let scheme = ALOSTW::new();
    test_hibe_multi_delegate_ok(scheme, "Jo", "Jo.46", vec![String::from("46")]);
}

#[test]
fn alost_w_auto_gen_test_23() {
    let scheme = ALOSTW::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "V7",
        "V7.Hz.j9.R6.ti",
        vec![
            String::from("Hz"),
            String::from("j9"),
            String::from("R6"),
            String::from("ti"),
        ],
    );
}

#[test]
fn alost_w_auto_gen_test_24() {
    let scheme = ALOSTW::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "pM.o0",
        "pM.o0.5Y.NO.x3",
        vec![String::from("5Y"), String::from("NO"), String::from("x3")],
    );
}

#[test]
fn alost_w_auto_gen_test_25() {
    let scheme = ALOSTW::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "ov.ez.U6",
        "ov.ez.U6.ES.nP",
        vec![String::from("ES"), String::from("nP")],
    );
}

#[test]
fn alost_w_auto_gen_test_26() {
    let scheme = ALOSTW::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "Ve.Ol.og.uA",
        "Ve.Ol.og.uA.AA",
        vec![String::from("AA")],
    );
}

#[test]
fn alost_w_auto_gen_test_27() {
    let scheme = ALOSTW::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "xx",
        "xx.76.A9.6W.fv.xI.Jj.Oh",
        vec![
            String::from("76"),
            String::from("A9"),
            String::from("6W"),
            String::from("fv"),
            String::from("xI"),
            String::from("Jj"),
            String::from("Oh"),
        ],
    );
}

#[test]
fn alost_w_auto_gen_test_28() {
    let scheme = ALOSTW::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "lQ.rt",
        "lQ.rt.wq.pF.sd.yG.vd.1L",
        vec![
            String::from("wq"),
            String::from("pF"),
            String::from("sd"),
            String::from("yG"),
            String::from("vd"),
            String::from("1L"),
        ],
    );
}

#[test]
fn alost_w_auto_gen_test_29() {
    let scheme = ALOSTW::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "dR.Qt.8L.wb",
        "dR.Qt.8L.wb.fG.Hb.AM.L7",
        vec![
            String::from("fG"),
            String::from("Hb"),
            String::from("AM"),
            String::from("L7"),
        ],
    );
}

#[test]
fn alost_w_auto_gen_test_30() {
    let scheme = ALOSTW::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "1S.bw.Sv.mX.Ax.iK",
        "1S.bw.Sv.mX.Ax.iK.T1.7x",
        vec![String::from("T1"), String::from("7x")],
    );
}

#[test]
fn alost_w_auto_gen_test_31() {
    let scheme = ALOSTW::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "AR.Dz.vq.cr.JW.nr.Mk",
        "AR.Dz.vq.cr.JW.nr.Mk.x2",
        vec![String::from("x2")],
    );
}

#[test]
fn alost_w_auto_gen_test_32() {
    let scheme = ALOSTW::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "Oy",
        "Oy.sF.cJ.1E.We.MU.B0.pF.sP.y5",
        vec![
            String::from("sF"),
            String::from("cJ"),
            String::from("1E"),
            String::from("We"),
            String::from("MU"),
            String::from("B0"),
            String::from("pF"),
            String::from("sP"),
            String::from("y5"),
        ],
    );
}

#[test]
fn alost_w_auto_gen_test_33() {
    let scheme = ALOSTW::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "2O.xT",
        "2O.xT.fx.0P.Wv.Rm.m6.Bv.8s.Yq",
        vec![
            String::from("fx"),
            String::from("0P"),
            String::from("Wv"),
            String::from("Rm"),
            String::from("m6"),
            String::from("Bv"),
            String::from("8s"),
            String::from("Yq"),
        ],
    );
}

#[test]
fn alost_w_auto_gen_test_34() {
    let scheme = ALOSTW::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "su.0S.XN.Qs.KW",
        "su.0S.XN.Qs.KW.VR.D4.up.fK.Pg",
        vec![
            String::from("VR"),
            String::from("D4"),
            String::from("up"),
            String::from("fK"),
            String::from("Pg"),
        ],
    );
}

#[test]
fn alost_w_auto_gen_test_35() {
    let scheme = ALOSTW::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "63.tV.TN.s0.mk.SE.P2",
        "63.tV.TN.s0.mk.SE.P2.UD.UE.ru",
        vec![String::from("UD"), String::from("UE"), String::from("ru")],
    );
}

#[test]
fn alost_w_auto_gen_test_36() {
    let scheme = ALOSTW::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "wH.Pl.hr.Kc.a6.kP.Ey.SF",
        "wH.Pl.hr.Kc.a6.kP.Ey.SF.VF.4e",
        vec![String::from("VF"), String::from("4e")],
    );
}

#[test]
fn alost_w_auto_gen_test_37() {
    let scheme = ALOSTW::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "WX.ZT.nu.Y2.xa.AI.Kw.Vr.Ln",
        "WX.ZT.nu.Y2.xa.AI.Kw.Vr.Ln.Te",
        vec![String::from("Te")],
    );
}
