mod common;
pub use common::*;

use ibe_schemes::idealized::ac_lwr::ACLWR;

#[test]
fn aclwr_auto_gen_test_1() {
    let scheme = ACLWR::new();
    test_hibe_decrypt_ok(scheme, "LO", "LO");
}

#[test]
fn aclwr_auto_gen_test_2() {
    let scheme = ACLWR::new();
    test_hibe_decrypt_ok(scheme, "xn", "xn.Uk");
}

#[test]
fn aclwr_auto_gen_test_3() {
    let scheme = ACLWR::new();
    test_hibe_decrypt_ok(scheme, "Zj.0C", "Zj.0C");
}

#[test]
fn aclwr_auto_gen_test_4() {
    let scheme = ACLWR::new();
    test_hibe_decrypt_ok(scheme, "Rg", "Rg.xe.zk.6U.ZF");
}

#[test]
fn aclwr_auto_gen_test_5() {
    let scheme = ACLWR::new();
    test_hibe_decrypt_ok(scheme, "cE.7b", "cE.7b.fl.aM.8w");
}

#[test]
fn aclwr_auto_gen_test_6() {
    let scheme = ACLWR::new();
    test_hibe_decrypt_ok(scheme, "Zg.Z4.h5", "Zg.Z4.h5.qL.lG");
}

#[test]
fn aclwr_auto_gen_test_7() {
    let scheme = ACLWR::new();
    test_hibe_decrypt_ok(scheme, "XI.Fy.qh.Rs", "XI.Fy.qh.Rs.Ww");
}

#[test]
fn aclwr_auto_gen_test_8() {
    let scheme = ACLWR::new();
    test_hibe_decrypt_ok(scheme, "oS.yV.iB.NZ.AK", "oS.yV.iB.NZ.AK");
}

#[test]
fn aclwr_auto_gen_test_9() {
    let scheme = ACLWR::new();
    test_hibe_decrypt_ok(scheme, "dN", "dN.j0.8W.4V.u7.Ms.fT.w1");
}

#[test]
fn aclwr_auto_gen_test_10() {
    let scheme = ACLWR::new();
    test_hibe_decrypt_ok(scheme, "Lo.nx", "Lo.nx.TC.wf.tM.jO.Jn.6U");
}

#[test]
fn aclwr_auto_gen_test_11() {
    let scheme = ACLWR::new();
    test_hibe_decrypt_ok(scheme, "YU.Uv.SP.2k", "YU.Uv.SP.2k.Ch.aB.lg.CC");
}

#[test]
fn aclwr_auto_gen_test_12() {
    let scheme = ACLWR::new();
    test_hibe_decrypt_ok(scheme, "R7.4t.J9.HI.bk.Hg", "R7.4t.J9.HI.bk.Hg.8z.k5");
}

#[test]
fn aclwr_auto_gen_test_13() {
    let scheme = ACLWR::new();
    test_hibe_decrypt_ok(scheme, "oa.Vs.il.2s.WH.3d.PQ", "oa.Vs.il.2s.WH.3d.PQ.Js");
}

#[test]
fn aclwr_auto_gen_test_14() {
    let scheme = ACLWR::new();
    test_hibe_decrypt_ok(scheme, "pt.4c.wT.eB.IR.kr.sM.Xs", "pt.4c.wT.eB.IR.kr.sM.Xs");
}

#[test]
fn aclwr_auto_gen_test_15() {
    let scheme = ACLWR::new();
    test_hibe_decrypt_ok(scheme, "h9", "h9.jV.Xc.So.FE.L3.i7.5n.Up.t6");
}

#[test]
fn aclwr_auto_gen_test_16() {
    let scheme = ACLWR::new();
    test_hibe_decrypt_ok(scheme, "Du.uW", "Du.uW.Sj.Ah.lo.xW.eS.vf.WV.4t");
}

#[test]
fn aclwr_auto_gen_test_17() {
    let scheme = ACLWR::new();
    test_hibe_decrypt_ok(scheme, "Rm.BX.K8.d0.ac", "Rm.BX.K8.d0.ac.Ya.dI.Gg.ve.j6");
}

#[test]
fn aclwr_auto_gen_test_18() {
    let scheme = ACLWR::new();
    test_hibe_decrypt_ok(
        scheme,
        "J1.Hi.rV.UC.fY.CZ.Uy",
        "J1.Hi.rV.UC.fY.CZ.Uy.sE.El.IL",
    );
}

#[test]
fn aclwr_auto_gen_test_19() {
    let scheme = ACLWR::new();
    test_hibe_decrypt_ok(
        scheme,
        "fU.1s.6A.pV.rO.nB.kV.rB",
        "fU.1s.6A.pV.rO.nB.kV.rB.W1.G7",
    );
}

#[test]
fn aclwr_auto_gen_test_20() {
    let scheme = ACLWR::new();
    test_hibe_decrypt_ok(
        scheme,
        "kU.SC.8y.S1.iD.2B.oJ.Au.To",
        "kU.SC.8y.S1.iD.2B.oJ.Au.To.QC",
    );
}

#[test]
fn aclwr_auto_gen_test_21() {
    let scheme = ACLWR::new();
    test_hibe_decrypt_ok(
        scheme,
        "rF.9Z.k8.Zu.B3.3y.sZ.WC.Yi.75",
        "rF.9Z.k8.Zu.B3.3y.sZ.WC.Yi.75",
    );
}

#[test]
fn ac_lwr_auto_gen_test_22() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(scheme, "0N", "0N.oy", vec![String::from("oy")]);
}

#[test]
fn ac_lwr_auto_gen_test_23() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "ws",
        "ws.OA.sE.xg.qJ",
        vec![
            String::from("OA"),
            String::from("sE"),
            String::from("xg"),
            String::from("qJ"),
        ],
    );
}

#[test]
fn ac_lwr_auto_gen_test_24() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "OY.vB",
        "OY.vB.IR.CN.Fy",
        vec![String::from("IR"), String::from("CN"), String::from("Fy")],
    );
}

#[test]
fn ac_lwr_auto_gen_test_25() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "TO.iN.R4",
        "TO.iN.R4.OM.Um",
        vec![String::from("OM"), String::from("Um")],
    );
}

#[test]
fn ac_lwr_auto_gen_test_26() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "er.C6.E9.xH",
        "er.C6.E9.xH.TN",
        vec![String::from("TN")],
    );
}

#[test]
fn ac_lwr_auto_gen_test_27() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "bm",
        "bm.sM.fK.Oj.Vt.KC.iV.yE",
        vec![
            String::from("sM"),
            String::from("fK"),
            String::from("Oj"),
            String::from("Vt"),
            String::from("KC"),
            String::from("iV"),
            String::from("yE"),
        ],
    );
}

#[test]
fn ac_lwr_auto_gen_test_28() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "2D.6r",
        "2D.6r.BF.F5.UX.Qg.1g.st",
        vec![
            String::from("BF"),
            String::from("F5"),
            String::from("UX"),
            String::from("Qg"),
            String::from("1g"),
            String::from("st"),
        ],
    );
}

#[test]
fn ac_lwr_auto_gen_test_29() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "Pp.LP.TI.OU",
        "Pp.LP.TI.OU.df.z5.Yj.wB",
        vec![
            String::from("df"),
            String::from("z5"),
            String::from("Yj"),
            String::from("wB"),
        ],
    );
}

#[test]
fn ac_lwr_auto_gen_test_30() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "2O.d8.TG.0C.XA.Qu",
        "2O.d8.TG.0C.XA.Qu.0k.Y3",
        vec![String::from("0k"), String::from("Y3")],
    );
}

#[test]
fn ac_lwr_auto_gen_test_31() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "9C.ll.RN.Fb.97.Su.Rl",
        "9C.ll.RN.Fb.97.Su.Rl.YN",
        vec![String::from("YN")],
    );
}

#[test]
fn ac_lwr_auto_gen_test_32() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "hy",
        "hy.MH.M2.UO.lu.oE.Yu.wL.GW.an",
        vec![
            String::from("MH"),
            String::from("M2"),
            String::from("UO"),
            String::from("lu"),
            String::from("oE"),
            String::from("Yu"),
            String::from("wL"),
            String::from("GW"),
            String::from("an"),
        ],
    );
}

#[test]
fn ac_lwr_auto_gen_test_33() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "j6.G3",
        "j6.G3.et.pT.RR.Zn.oB.pq.HF.T3",
        vec![
            String::from("et"),
            String::from("pT"),
            String::from("RR"),
            String::from("Zn"),
            String::from("oB"),
            String::from("pq"),
            String::from("HF"),
            String::from("T3"),
        ],
    );
}

#[test]
fn ac_lwr_auto_gen_test_34() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "qm.wv.1w.IJ.wO",
        "qm.wv.1w.IJ.wO.bH.KD.PM.lK.QU",
        vec![
            String::from("bH"),
            String::from("KD"),
            String::from("PM"),
            String::from("lK"),
            String::from("QU"),
        ],
    );
}

#[test]
fn ac_lwr_auto_gen_test_35() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "aV.PI.cr.pq.No.ea.Vz",
        "aV.PI.cr.pq.No.ea.Vz.xj.Tz.4V",
        vec![String::from("xj"), String::from("Tz"), String::from("4V")],
    );
}

#[test]
fn ac_lwr_auto_gen_test_36() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "22.S0.bR.Sm.Ua.PX.ck.16",
        "22.S0.bR.Sm.Ua.PX.ck.16.9w.KA",
        vec![String::from("9w"), String::from("KA")],
    );
}

#[test]
fn ac_lwr_auto_gen_test_37() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "oE.DT.3b.dO.CU.mr.y9.vt.RN",
        "oE.DT.3b.dO.CU.mr.y9.vt.RN.xl",
        vec![String::from("xl")],
    );
}
