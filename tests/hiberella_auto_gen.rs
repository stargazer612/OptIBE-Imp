mod common;
pub use common::*;

use ibe_schemes::idealized::hiberella::Hiberella;

#[test]
fn hiberella_auto_gen_test_1() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "2w", "2w");
}

#[test]
fn hiberella_auto_gen_test_2() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "hj", "hj.mE");
}

#[test]
fn hiberella_auto_gen_test_3() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "fT.z3", "fT.z3");
}

#[test]
fn hiberella_auto_gen_test_4() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Nl", "Nl.Yr.50");
}

#[test]
fn hiberella_auto_gen_test_5() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "hk.49", "hk.49.75");
}

#[test]
fn hiberella_auto_gen_test_6() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Nb.8G.nn", "Nb.8G.nn");
}

#[test]
fn hiberella_auto_gen_test_7() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "8S", "8S.xR.bQ.3N");
}

#[test]
fn hiberella_auto_gen_test_8() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "cO.0p", "cO.0p.90.hr");
}

#[test]
fn hiberella_auto_gen_test_9() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "50.rn.R0", "50.rn.R0.kv");
}

#[test]
fn hiberella_auto_gen_test_10() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "kW.sH.3i.5e", "kW.sH.3i.5e");
}

#[test]
fn hiberella_auto_gen_test_11() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "R3", "R3.Iw.33.Xf.1I");
}

#[test]
fn hiberella_auto_gen_test_12() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "PC.3z", "PC.3z.xG.4M.s9");
}

#[test]
fn hiberella_auto_gen_test_13() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "ZL.qY.pV", "ZL.qY.pV.qh.ix");
}

#[test]
fn hiberella_auto_gen_test_14() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "UL.Fh.N9.y4", "UL.Fh.N9.y4.A9");
}

#[test]
fn hiberella_auto_gen_test_15() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "tu.0K.1U.KA.2X", "tu.0K.1U.KA.2X");
}

#[test]
fn hiberella_auto_gen_test_16() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "5d", "5d.5Z.Bp.Zp.8Q.EU");
}

#[test]
fn hiberella_auto_gen_test_17() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "wg.gZ", "wg.gZ.66.Aa.BB.KN");
}

#[test]
fn hiberella_auto_gen_test_18() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "re.n4.dj", "re.n4.dj.ez.7E.QZ");
}

#[test]
fn hiberella_auto_gen_test_19() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "SN.nO.Wv.pk", "SN.nO.Wv.pk.1g.RE");
}

#[test]
fn hiberella_auto_gen_test_20() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "lM.iX.MK.h3.88", "lM.iX.MK.h3.88.lm");
}

#[test]
fn hiberella_auto_gen_test_21() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "d6.Nc.3H.zv.vK.yj", "d6.Nc.3H.zv.vK.yj");
}

#[test]
fn hiberella_auto_gen_test_22() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "4T", "4T.Oh.3v.mv.I5.3o.wv");
}

#[test]
fn hiberella_auto_gen_test_23() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Ke.hE", "Ke.hE.T7.Mk.DV.8R.hc");
}

#[test]
fn hiberella_auto_gen_test_24() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "xD.Od.7J", "xD.Od.7J.AP.wx.ri.0W");
}

#[test]
fn hiberella_auto_gen_test_25() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "XR.UK.Vb.FQ", "XR.UK.Vb.FQ.vc.H5.eN");
}

#[test]
fn hiberella_auto_gen_test_26() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "b4.cs.bX.ep.wo", "b4.cs.bX.ep.wo.QP.Xm");
}

#[test]
fn hiberella_auto_gen_test_27() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "ig.rb.Qa.pS.v3.bg", "ig.rb.Qa.pS.v3.bg.zB");
}

#[test]
fn hiberella_auto_gen_test_28() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Er.Vh.Zs.fA.vu.33.gh", "Er.Vh.Zs.fA.vu.33.gh");
}

#[test]
fn hiberella_auto_gen_test_29() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "d7", "d7.wM.4B.Fi.c0.cV.mE.N3");
}

#[test]
fn hiberella_auto_gen_test_30() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "tE.X0", "tE.X0.Zg.wm.SP.Jx.af.XU");
}

#[test]
fn hiberella_auto_gen_test_31() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "qA.aV.io", "qA.aV.io.et.ff.ip.9V.es");
}

#[test]
fn hiberella_auto_gen_test_32() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "8W.vS.ek.jO", "8W.vS.ek.jO.nm.BX.LO.Xf");
}

#[test]
fn hiberella_auto_gen_test_33() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "FY.2V.Wp.wg.VZ", "FY.2V.Wp.wg.VZ.lT.Xx.Kp");
}

#[test]
fn hiberella_auto_gen_test_34() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Da.eq.sa.TQ.q3.NI", "Da.eq.sa.TQ.q3.NI.Ig.Zz");
}

#[test]
fn hiberella_auto_gen_test_35() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "gy.rv.TM.KR.Bu.4P.6i", "gy.rv.TM.KR.Bu.4P.6i.Fe");
}

#[test]
fn hiberella_auto_gen_test_36() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "S3.Dm.Kr.hq.RZ.yd.LL.Fg", "S3.Dm.Kr.hq.RZ.yd.LL.Fg");
}

#[test]
fn hiberella_auto_gen_test_37() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "It", "It.dg.0D.SK.GD.bz.P0.pA.PG");
}

#[test]
fn hiberella_auto_gen_test_38() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "6n.UC", "6n.UC.Qa.WE.xW.rN.n6.Yw.Rl");
}

#[test]
fn hiberella_auto_gen_test_39() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "eg.sp.fw", "eg.sp.fw.5u.k3.Qm.Au.96.Wm");
}

#[test]
fn hiberella_auto_gen_test_40() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "5l.o2.Tk.KZ", "5l.o2.Tk.KZ.tC.lo.oz.CK.4r");
}

#[test]
fn hiberella_auto_gen_test_41() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "YV.Q0.rw.kk.wT", "YV.Q0.rw.kk.wT.v1.hv.GV.v5");
}

#[test]
fn hiberella_auto_gen_test_42() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "HT.PH.7l.UR.CP.bf", "HT.PH.7l.UR.CP.bf.yB.yA.3f");
}

#[test]
fn hiberella_auto_gen_test_43() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "EM.r5.3o.Gt.EQ.aS.hX", "EM.r5.3o.Gt.EQ.aS.hX.jw.Ol");
}

#[test]
fn hiberella_auto_gen_test_44() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "77.gO.0S.4m.HD.9k.Uq.2i",
        "77.gO.0S.4m.HD.9k.Uq.2i.y4",
    );
}

#[test]
fn hiberella_auto_gen_test_45() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "te.Yj.G0.bu.Ra.Ec.5i.iL.fH",
        "te.Yj.G0.bu.Ra.Ec.5i.iL.fH",
    );
}

#[test]
fn hiberella_auto_gen_test_46() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Ea", "Ea.OV.2k.Vg.KH.ef.Fv.GV.5L.0N");
}

#[test]
fn hiberella_auto_gen_test_47() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Jy.iz", "Jy.iz.mV.Ib.b7.yj.Tt.b1.L8.5c");
}

#[test]
fn hiberella_auto_gen_test_48() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "qj.qT.eG", "qj.qT.eG.GS.7l.Yb.yB.hr.UV.QI");
}

#[test]
fn hiberella_auto_gen_test_49() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "ug.BN.rN.qe", "ug.BN.rN.qe.eT.M1.Is.c7.C5.E4");
}

#[test]
fn hiberella_auto_gen_test_50() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "7n.Ji.PT.Gk.i6", "7n.Ji.PT.Gk.i6.bK.80.fE.hZ.rI");
}

#[test]
fn hiberella_auto_gen_test_51() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "VI.C7.m0.jj.EG.Hc", "VI.C7.m0.jj.EG.Hc.Yk.QS.o9.J9");
}

#[test]
fn hiberella_auto_gen_test_52() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "8F.SG.L7.jB.bO.7a.MH",
        "8F.SG.L7.jB.bO.7a.MH.Dx.jI.zf",
    );
}

#[test]
fn hiberella_auto_gen_test_53() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Pb.5u.Lg.Sv.Pn.i9.aE.Zq",
        "Pb.5u.Lg.Sv.Pn.i9.aE.Zq.jY.rA",
    );
}

#[test]
fn hiberella_auto_gen_test_54() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "NP.Xs.rt.xz.93.hl.s8.9n.pK",
        "NP.Xs.rt.xz.93.hl.s8.9n.pK.FF",
    );
}

#[test]
fn hiberella_auto_gen_test_55() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "CT.sh.Ff.NB.mL.hj.aX.pM.JR.gM",
        "CT.sh.Ff.NB.mL.hj.aX.pM.JR.gM",
    );
}

#[test]
fn hiberella_auto_gen_test_56() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "p3", "p3.RP.nc.uB.Jy.RC.5A.wy.Hz.d7.jH");
}

#[test]
fn hiberella_auto_gen_test_57() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "or.RD", "or.RD.7Z.rF.2y.Hb.sr.OW.ou.oZ.H2");
}

#[test]
fn hiberella_auto_gen_test_58() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "9s.Jf.SX", "9s.Jf.SX.E1.3V.lo.2D.jM.Mt.x4.Tp");
}

#[test]
fn hiberella_auto_gen_test_59() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "6J.AD.fs.vb", "6J.AD.fs.vb.ZW.6a.EF.B1.D8.mC.HG");
}

#[test]
fn hiberella_auto_gen_test_60() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Ld.U4.Pb.Pk.8c", "Ld.U4.Pb.Pk.8c.Nq.Wn.3O.3h.mq.lO");
}

#[test]
fn hiberella_auto_gen_test_61() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "QW.9J.Gz.V3.Fa.y8",
        "QW.9J.Gz.V3.Fa.y8.Mc.oe.5C.SD.gK",
    );
}

#[test]
fn hiberella_auto_gen_test_62() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "D4.5G.QF.9x.NY.cD.GX",
        "D4.5G.QF.9x.NY.cD.GX.Cw.pZ.Vv.5U",
    );
}

#[test]
fn hiberella_auto_gen_test_63() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "IB.mE.pA.mf.gO.uW.7v.hk",
        "IB.mE.pA.mf.gO.uW.7v.hk.pM.WL.Gv",
    );
}

#[test]
fn hiberella_auto_gen_test_64() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "7Q.9q.As.ew.Sz.6W.W1.8Q.2x",
        "7Q.9q.As.ew.Sz.6W.W1.8Q.2x.rZ.KX",
    );
}

#[test]
fn hiberella_auto_gen_test_65() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Go.Kd.2A.Ml.MS.ZC.lc.0Q.R8.k2",
        "Go.Kd.2A.Ml.MS.ZC.lc.0Q.R8.k2.cl",
    );
}

#[test]
fn hiberella_auto_gen_test_66() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "iR.vP.vL.Yb.er.Gb.lK.m4.07.lI.ad",
        "iR.vP.vL.Yb.er.Gb.lK.m4.07.lI.ad",
    );
}

#[test]
fn hiberella_auto_gen_test_67() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "9u", "9u.wA.aP.8t.U4.jr.0G.yu.SB.S4.0l.9O");
}

#[test]
fn hiberella_auto_gen_test_68() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "29.Bd", "29.Bd.Wu.w5.kz.vN.Uq.bl.f0.uG.g7.I7");
}

#[test]
fn hiberella_auto_gen_test_69() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "bo.NS.XL", "bo.NS.XL.df.85.7p.oI.Yk.I9.YQ.Yz.lo");
}

#[test]
fn hiberella_auto_gen_test_70() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "RO.R1.nM.P1", "RO.R1.nM.P1.F6.3s.lZ.c3.zN.rK.P7.GN");
}

#[test]
fn hiberella_auto_gen_test_71() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "9M.lT.c8.Q5.eR",
        "9M.lT.c8.Q5.eR.w1.S8.nL.8e.ZH.h9.hg",
    );
}

#[test]
fn hiberella_auto_gen_test_72() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "nI.Cf.wh.sg.nm.Rx",
        "nI.Cf.wh.sg.nm.Rx.Nq.NE.Ng.BO.xE.SH",
    );
}

#[test]
fn hiberella_auto_gen_test_73() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Wy.ff.NX.sJ.GL.Xt.3P",
        "Wy.ff.NX.sJ.GL.Xt.3P.8h.56.6k.Og.fo",
    );
}

#[test]
fn hiberella_auto_gen_test_74() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "wf.h0.lE.So.qP.VB.Pn.VO",
        "wf.h0.lE.So.qP.VB.Pn.VO.7e.eT.39.wW",
    );
}

#[test]
fn hiberella_auto_gen_test_75() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "61.Kh.1Z.C3.aV.Dh.UV.mH.Xa",
        "61.Kh.1Z.C3.aV.Dh.UV.mH.Xa.6M.Ok.iz",
    );
}

#[test]
fn hiberella_auto_gen_test_76() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "qN.wh.JK.Kg.xC.fC.59.mt.v5.4P",
        "qN.wh.JK.Kg.xC.fC.59.mt.v5.4P.OM.VS",
    );
}

#[test]
fn hiberella_auto_gen_test_77() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "63.oU.oY.hE.dW.Fb.7j.7h.1e.9j.dG",
        "63.oU.oY.hE.dW.Fb.7j.7h.1e.9j.dG.cJ",
    );
}

#[test]
fn hiberella_auto_gen_test_78() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Db.Jm.AJ.QJ.Th.0A.MG.Id.Od.KR.rG.N0",
        "Db.Jm.AJ.QJ.Th.0A.MG.Id.Od.KR.rG.N0",
    );
}

#[test]
fn hiberella_auto_gen_test_79() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "GZ", "GZ.Qx.Tx.2o.ye.EM.NM.3x.Jv.Oe.Ly.Lm.y3");
}

#[test]
fn hiberella_auto_gen_test_80() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "cv.5L", "cv.5L.35.He.oo.0w.OX.tC.Ig.2I.B0.Uk.kz");
}

#[test]
fn hiberella_auto_gen_test_81() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "s6.i5.Pn", "s6.i5.Pn.Fk.2g.wf.ET.Pn.ha.un.eY.B2.61");
}

#[test]
fn hiberella_auto_gen_test_82() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "sw.Oy.n4.We",
        "sw.Oy.n4.We.65.zn.ls.zG.1c.20.jE.eX.I5",
    );
}

#[test]
fn hiberella_auto_gen_test_83() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "CZ.96.mm.sf.cB",
        "CZ.96.mm.sf.cB.TB.nB.Aq.4V.KI.CS.4c.wF",
    );
}

#[test]
fn hiberella_auto_gen_test_84() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "D4.0z.ao.CP.wV.f4",
        "D4.0z.ao.CP.wV.f4.kQ.j7.dE.o4.e5.5g.XA",
    );
}

#[test]
fn hiberella_auto_gen_test_85() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "4o.8S.a0.l4.W7.XL.x4",
        "4o.8S.a0.l4.W7.XL.x4.r9.X0.6C.d9.p1.fu",
    );
}

#[test]
fn hiberella_auto_gen_test_86() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Hw.PQ.wa.7L.wh.0L.Ja.2p",
        "Hw.PQ.wa.7L.wh.0L.Ja.2p.10.UT.W9.cx.xA",
    );
}

#[test]
fn hiberella_auto_gen_test_87() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "k7.uK.Er.uF.MZ.rV.sW.5e.LN",
        "k7.uK.Er.uF.MZ.rV.sW.5e.LN.Z2.99.D1.u0",
    );
}

#[test]
fn hiberella_auto_gen_test_88() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Fo.As.H6.yn.EJ.01.ak.NF.CE.xN",
        "Fo.As.H6.yn.EJ.01.ak.NF.CE.xN.th.Nn.gb",
    );
}

#[test]
fn hiberella_auto_gen_test_89() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "ot.28.Fr.aS.Gp.lb.aI.DO.Pz.QX.JG",
        "ot.28.Fr.aS.Gp.lb.aI.DO.Pz.QX.JG.8x.1Z",
    );
}

#[test]
fn hiberella_auto_gen_test_90() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "fA.Hw.UI.4M.ox.sY.5N.Tr.jA.dO.mo.1T",
        "fA.Hw.UI.4M.ox.sY.5N.Tr.jA.dO.mo.1T.Az",
    );
}

#[test]
fn hiberella_auto_gen_test_91() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "N9.fw.OQ.wt.uJ.d1.6S.df.Lk.81.iT.e5.Ts",
        "N9.fw.OQ.wt.uJ.d1.6S.df.Lk.81.iT.e5.Ts",
    );
}

#[test]
fn hiberella_auto_gen_test_92() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "H0", "H0.cn.AL.SS.gV.k5.em.nR.vI.p0.mM.j5.9L.UW");
}

#[test]
fn hiberella_auto_gen_test_93() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "aU.z0", "aU.z0.je.CV.z0.74.9N.xb.rR.02.Ux.ve.qd.k4");
}

#[test]
fn hiberella_auto_gen_test_94() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "zz.2X.yw",
        "zz.2X.yw.YF.BL.mt.n0.GX.Vf.PT.jK.sx.Zc.62",
    );
}

#[test]
fn hiberella_auto_gen_test_95() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "ex.K0.aj.Fe",
        "ex.K0.aj.Fe.Yt.sD.5t.kO.3w.Dz.op.bG.hm.6i",
    );
}

#[test]
fn hiberella_auto_gen_test_96() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "YC.O0.IY.oM.8g",
        "YC.O0.IY.oM.8g.Ri.vs.sA.Bf.31.ij.8f.g7.U6",
    );
}

#[test]
fn hiberella_auto_gen_test_97() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "oZ.RD.Iv.Cv.38.8R",
        "oZ.RD.Iv.Cv.38.8R.Zk.zt.F8.PB.NK.mB.Kf.Q4",
    );
}

#[test]
fn hiberella_auto_gen_test_98() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "9A.n4.kh.Yv.fn.G2.vH",
        "9A.n4.kh.Yv.fn.G2.vH.dT.3K.QN.1l.Dj.q9.Lk",
    );
}

#[test]
fn hiberella_auto_gen_test_99() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "IB.Ww.Yl.BX.Uu.87.yo.bm",
        "IB.Ww.Yl.BX.Uu.87.yo.bm.qS.Nm.9u.iz.Bo.Wl",
    );
}

#[test]
fn hiberella_auto_gen_test_100() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "uT.Qw.tr.cJ.9s.BK.cl.cv.uI",
        "uT.Qw.tr.cJ.9s.BK.cl.cv.uI.XT.NK.5i.97.bH",
    );
}

#[test]
fn hiberella_auto_gen_test_101() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "lz.dW.GA.Pc.Nv.5g.EZ.h3.YU.ym",
        "lz.dW.GA.Pc.Nv.5g.EZ.h3.YU.ym.Vs.nk.Uc.7s",
    );
}

#[test]
fn hiberella_auto_gen_test_102() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "gj.jB.EF.ms.M1.Ke.sL.EW.a3.CC.AD",
        "gj.jB.EF.ms.M1.Ke.sL.EW.a3.CC.AD.u7.7x.UA",
    );
}

#[test]
fn hiberella_auto_gen_test_103() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "cm.6U.T5.qg.j0.Eu.1d.Qv.Mj.93.4M.ED",
        "cm.6U.T5.qg.j0.Eu.1d.Qv.Mj.93.4M.ED.fT.XD",
    );
}

#[test]
fn hiberella_auto_gen_test_104() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "o9.sI.BO.MP.xF.a8.ob.JJ.fc.gt.AO.9g.5y",
        "o9.sI.BO.MP.xF.a8.ob.JJ.fc.gt.AO.9g.5y.TR",
    );
}

#[test]
fn hiberella_auto_gen_test_105() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "jG.i6.0s.5d.K1.eQ.2l.wZ.Ue.dF.xm.UM.Pm.JF",
        "jG.i6.0s.5d.K1.eQ.2l.wZ.Ue.dF.xm.UM.Pm.JF",
    );
}

#[test]
fn hiberella_auto_gen_test_106() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "kW", "kW.lM.ZC.LX.fU.au.bd.Um.jn.s7.SX.av.vW.RI.v4");
}

#[test]
fn hiberella_auto_gen_test_107() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "2g.D9",
        "2g.D9.kH.X5.5W.kV.ez.mV.zZ.Jg.Ry.fO.9r.Am.0i",
    );
}

#[test]
fn hiberella_auto_gen_test_108() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "F8.Cc.AK",
        "F8.Cc.AK.BE.8I.cl.jO.oc.FB.Dl.jF.Y8.nX.3U.QY",
    );
}

#[test]
fn hiberella_auto_gen_test_109() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Cm.DV.5q.ug",
        "Cm.DV.5q.ug.oh.i5.sK.2G.kg.SD.ka.lG.mH.4c.5D",
    );
}

#[test]
fn hiberella_auto_gen_test_110() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "VN.qT.QU.8L.J0",
        "VN.qT.QU.8L.J0.4C.Dq.fG.TC.cL.3t.Wj.Dh.aO.aI",
    );
}

#[test]
fn hiberella_auto_gen_test_111() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "ie.7g.Eu.1F.Fo.X2",
        "ie.7g.Eu.1F.Fo.X2.qV.KO.W5.Q0.OX.q2.tF.wq.y6",
    );
}

#[test]
fn hiberella_auto_gen_test_112() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "fb.m9.WQ.UQ.RS.zk.gD",
        "fb.m9.WQ.UQ.RS.zk.gD.Gq.78.sa.xV.Rt.NP.ce.Ka",
    );
}

#[test]
fn hiberella_auto_gen_test_113() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "a7.10.7J.7N.ji.PJ.4F.Co",
        "a7.10.7J.7N.ji.PJ.4F.Co.J2.5L.3F.22.Ln.Hw.Un",
    );
}

#[test]
fn hiberella_auto_gen_test_114() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "no.BD.Hj.7F.LR.nN.qd.kA.cr",
        "no.BD.Hj.7F.LR.nN.qd.kA.cr.fg.uA.te.HB.P2.l3",
    );
}

#[test]
fn hiberella_auto_gen_test_115() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "e1.6s.uF.oe.uR.fa.LZ.qJ.h1.G7",
        "e1.6s.uF.oe.uR.fa.LZ.qJ.h1.G7.B3.xk.JL.kQ.12",
    );
}

#[test]
fn hiberella_auto_gen_test_116() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "fP.Ul.vl.fz.YQ.bW.eg.mt.5F.A0.YQ",
        "fP.Ul.vl.fz.YQ.bW.eg.mt.5F.A0.YQ.j0.PE.QR.2r",
    );
}

#[test]
fn hiberella_auto_gen_test_117() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "lT.xs.LS.tu.z6.wf.Ya.1F.eu.2r.Zb.8Z",
        "lT.xs.LS.tu.z6.wf.Ya.1F.eu.2r.Zb.8Z.a8.Hp.ub",
    );
}

#[test]
fn hiberella_auto_gen_test_118() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "yq.uK.L3.gN.4W.XT.Sn.XR.vx.R6.W8.1L.WQ",
        "yq.uK.L3.gN.4W.XT.Sn.XR.vx.R6.W8.1L.WQ.Ji.SG",
    );
}

#[test]
fn hiberella_auto_gen_test_119() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "sd.oT.Qj.Wc.Yt.hC.d6.HM.5S.sz.6n.0X.6h.kM",
        "sd.oT.Qj.Wc.Yt.hC.d6.HM.5S.sz.6n.0X.6h.kM.ZK",
    );
}

#[test]
fn hiberella_auto_gen_test_120() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Zx.fF.tx.RE.pk.r9.Lz.a9.dn.2h.lP.YD.C0.q1.8f",
        "Zx.fF.tx.RE.pk.r9.Lz.a9.dn.2h.lP.YD.C0.q1.8f",
    );
}

#[test]
fn hiberella_auto_gen_test_121() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "65", "65");
}

#[test]
fn hiberella_auto_gen_test_122() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "ij", "ij.BT");
}

#[test]
fn hiberella_auto_gen_test_123() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "pm.zt", "pm.zt");
}

#[test]
fn hiberella_auto_gen_test_124() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Rl", "Rl.Tr.L7");
}

#[test]
fn hiberella_auto_gen_test_125() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "wz.BR", "wz.BR.Bf");
}

#[test]
fn hiberella_auto_gen_test_126() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "fT.xq.fV", "fT.xq.fV");
}

#[test]
fn hiberella_auto_gen_test_127() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "wS", "wS.Lb.9Z.oP");
}

#[test]
fn hiberella_auto_gen_test_128() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "4g.aT", "4g.aT.1W.l8");
}

#[test]
fn hiberella_auto_gen_test_129() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "xk.wb.nD", "xk.wb.nD.vU");
}

#[test]
fn hiberella_auto_gen_test_130() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "GV.Ug.xW.Ow", "GV.Ug.xW.Ow");
}

#[test]
fn hiberella_auto_gen_test_131() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Lv", "Lv.Pl.iL.bF.5C");
}

#[test]
fn hiberella_auto_gen_test_132() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "1N.VS", "1N.VS.wT.am.x0");
}

#[test]
fn hiberella_auto_gen_test_133() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "xm.TN.YD", "xm.TN.YD.rf.to");
}

#[test]
fn hiberella_auto_gen_test_134() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "m6.08.LU.Zv", "m6.08.LU.Zv.87");
}

#[test]
fn hiberella_auto_gen_test_135() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "bc.Wh.Oo.hX.HO", "bc.Wh.Oo.hX.HO");
}

#[test]
fn hiberella_auto_gen_test_136() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "gi", "gi.OW.X2.HG.Cu.aU");
}

#[test]
fn hiberella_auto_gen_test_137() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "BW.2P", "BW.2P.V6.MO.lp.Bs");
}

#[test]
fn hiberella_auto_gen_test_138() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "L7.xm.KK", "L7.xm.KK.g6.Yb.bM");
}

#[test]
fn hiberella_auto_gen_test_139() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Ax.Mb.kn.Dn", "Ax.Mb.kn.Dn.cd.8m");
}

#[test]
fn hiberella_auto_gen_test_140() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "gU.Wo.4K.le.bi", "gU.Wo.4K.le.bi.K3");
}

#[test]
fn hiberella_auto_gen_test_141() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "He.6V.m3.8i.rJ.8K", "He.6V.m3.8i.rJ.8K");
}

#[test]
fn hiberella_auto_gen_test_142() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "cb", "cb.s3.qa.KE.2d.YX.tS");
}

#[test]
fn hiberella_auto_gen_test_143() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Pr.bI", "Pr.bI.lx.dS.fX.O0.ch");
}

#[test]
fn hiberella_auto_gen_test_144() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "iV.Qm.GG", "iV.Qm.GG.tE.fZ.bx.M5");
}

#[test]
fn hiberella_auto_gen_test_145() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "5L.da.HI.1R", "5L.da.HI.1R.Co.QA.50");
}

#[test]
fn hiberella_auto_gen_test_146() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "2U.ma.XY.AD.Hk", "2U.ma.XY.AD.Hk.WD.Sm");
}

#[test]
fn hiberella_auto_gen_test_147() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "rK.9d.YF.nu.Rs.OZ", "rK.9d.YF.nu.Rs.OZ.in");
}

#[test]
fn hiberella_auto_gen_test_148() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "sq.TL.Pa.58.CP.cs.Ou", "sq.TL.Pa.58.CP.cs.Ou");
}

#[test]
fn hiberella_auto_gen_test_149() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "sY", "sY.wE.F6.CW.84.nP.BE.Io");
}

#[test]
fn hiberella_auto_gen_test_150() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "5v.dQ", "5v.dQ.vG.Fj.Vd.Cp.I7.Wu");
}

#[test]
fn hiberella_auto_gen_test_151() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "i4.DQ.JG", "i4.DQ.JG.Yy.9L.t5.FQ.HQ");
}

#[test]
fn hiberella_auto_gen_test_152() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Na.yZ.3L.v8", "Na.yZ.3L.v8.Tr.Km.PA.cp");
}

#[test]
fn hiberella_auto_gen_test_153() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "y2.90.o1.lU.id", "y2.90.o1.lU.id.ZG.TX.7m");
}

#[test]
fn hiberella_auto_gen_test_154() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "JE.pM.QA.Kd.Ff.XX", "JE.pM.QA.Kd.Ff.XX.06.6M");
}

#[test]
fn hiberella_auto_gen_test_155() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "cC.bG.am.1f.s1.ax.on", "cC.bG.am.1f.s1.ax.on.Mm");
}

#[test]
fn hiberella_auto_gen_test_156() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "nR.PD.58.ua.8P.xH.FR.Kv", "nR.PD.58.ua.8P.xH.FR.Kv");
}

#[test]
fn hiberella_auto_gen_test_157() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "3f", "3f.88.l4.3j.ej.T7.ED.KL.F7");
}

#[test]
fn hiberella_auto_gen_test_158() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "OO.zO", "OO.zO.IQ.Vh.CJ.LK.A5.5X.ia");
}

#[test]
fn hiberella_auto_gen_test_159() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Kk.Ui.kX", "Kk.Ui.kX.id.EY.36.5G.Fe.2A");
}

#[test]
fn hiberella_auto_gen_test_160() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "2n.KH.0z.PT", "2n.KH.0z.PT.sY.qn.jR.xp.A3");
}

#[test]
fn hiberella_auto_gen_test_161() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "GW.s7.tw.cl.l8", "GW.s7.tw.cl.l8.z2.9u.nu.nV");
}

#[test]
fn hiberella_auto_gen_test_162() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "aC.yy.OM.Uu.MA.1m", "aC.yy.OM.Uu.MA.1m.Wq.e4.m6");
}

#[test]
fn hiberella_auto_gen_test_163() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "7j.V4.OK.Ia.X4.1V.AY", "7j.V4.OK.Ia.X4.1V.AY.1h.MQ");
}

#[test]
fn hiberella_auto_gen_test_164() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "UV.pj.nS.lh.m4.E0.ba.K3",
        "UV.pj.nS.lh.m4.E0.ba.K3.HS",
    );
}

#[test]
fn hiberella_auto_gen_test_165() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "F9.jo.Sm.ng.6U.US.kB.75.X4",
        "F9.jo.Sm.ng.6U.US.kB.75.X4",
    );
}

#[test]
fn hiberella_auto_gen_test_166() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "YV", "YV.9z.Oj.ge.xM.MY.Ve.ZL.IP.Fy");
}

#[test]
fn hiberella_auto_gen_test_167() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Si.Zc", "Si.Zc.9g.Rt.VC.cs.pa.Ks.ps.B7");
}

#[test]
fn hiberella_auto_gen_test_168() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "4P.4A.xh", "4P.4A.xh.OO.6w.1j.kS.Fc.yU.Oy");
}

#[test]
fn hiberella_auto_gen_test_169() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "uo.x5.yH.zH", "uo.x5.yH.zH.u0.Qz.bl.Oc.Nw.hB");
}

#[test]
fn hiberella_auto_gen_test_170() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "0z.q1.Yb.0b.nc", "0z.q1.Yb.0b.nc.XX.QX.J0.pC.jc");
}

#[test]
fn hiberella_auto_gen_test_171() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Ul.yf.De.X4.0P.tX", "Ul.yf.De.X4.0P.tX.3K.hm.fC.Dn");
}

#[test]
fn hiberella_auto_gen_test_172() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "kc.W6.xb.fI.SZ.Gq.R3",
        "kc.W6.xb.fI.SZ.Gq.R3.8g.VB.PJ",
    );
}

#[test]
fn hiberella_auto_gen_test_173() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "et.Ns.ot.fH.qa.e4.rs.O5",
        "et.Ns.ot.fH.qa.e4.rs.O5.0G.Jj",
    );
}

#[test]
fn hiberella_auto_gen_test_174() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "XU.Mb.ex.vD.mf.ln.AH.Q5.uj",
        "XU.Mb.ex.vD.mf.ln.AH.Q5.uj.bZ",
    );
}

#[test]
fn hiberella_auto_gen_test_175() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "px.yy.BM.hu.0k.FH.PN.rC.ZZ.0C",
        "px.yy.BM.hu.0k.FH.PN.rC.ZZ.0C",
    );
}

#[test]
fn hiberella_auto_gen_test_176() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "4k", "4k.Cu.Ms.hh.Ba.31.th.Oo.cA.m9.HM");
}

#[test]
fn hiberella_auto_gen_test_177() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "ig.m8", "ig.m8.Fk.EK.8N.K1.3L.z0.em.TF.yB");
}

#[test]
fn hiberella_auto_gen_test_178() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "DH.aM.E9", "DH.aM.E9.Ra.mb.E2.Bm.jH.jJ.bL.2C");
}

#[test]
fn hiberella_auto_gen_test_179() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "1L.xi.kC.rp", "1L.xi.kC.rp.nE.TC.Q2.6T.KW.7q.qa");
}

#[test]
fn hiberella_auto_gen_test_180() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "cz.4K.Hn.bu.cW", "cz.4K.Hn.bu.cW.zW.Sp.Vp.2i.sE.Ra");
}

#[test]
fn hiberella_auto_gen_test_181() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "8F.QN.zR.62.6o.wM",
        "8F.QN.zR.62.6o.wM.J6.Df.4H.uo.Jp",
    );
}

#[test]
fn hiberella_auto_gen_test_182() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Oa.5x.gv.Xn.n8.0t.JR",
        "Oa.5x.gv.Xn.n8.0t.JR.we.El.74.zO",
    );
}

#[test]
fn hiberella_auto_gen_test_183() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "LH.NM.Tz.cQ.VZ.Av.G1.6X",
        "LH.NM.Tz.cQ.VZ.Av.G1.6X.p3.Li.c4",
    );
}

#[test]
fn hiberella_auto_gen_test_184() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Nd.qY.k3.Sn.Lp.1I.9p.0f.ic",
        "Nd.qY.k3.Sn.Lp.1I.9p.0f.ic.Ea.Cd",
    );
}

#[test]
fn hiberella_auto_gen_test_185() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "sT.LN.Ur.ya.Mn.nZ.Jr.LP.1y.V1",
        "sT.LN.Ur.ya.Mn.nZ.Jr.LP.1y.V1.aG",
    );
}

#[test]
fn hiberella_auto_gen_test_186() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "60.kQ.JX.PD.0d.ZM.NF.bL.MS.ii.4Z",
        "60.kQ.JX.PD.0d.ZM.NF.bL.MS.ii.4Z",
    );
}

#[test]
fn hiberella_auto_gen_test_187() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "hj", "hj.oa.51.WM.l2.WC.NL.v2.wz.Fw.8c.sx");
}

#[test]
fn hiberella_auto_gen_test_188() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "di.Md", "di.Md.HH.u8.YG.Ub.4U.wj.wd.tT.OQ.rU");
}

#[test]
fn hiberella_auto_gen_test_189() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "DJ.u3.Ez", "DJ.u3.Ez.TR.FW.SH.LV.vy.E6.IE.ar.7z");
}

#[test]
fn hiberella_auto_gen_test_190() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "O7.al.z8.ON", "O7.al.z8.ON.ug.Rq.gf.yw.cr.9d.GD.D5");
}

#[test]
fn hiberella_auto_gen_test_191() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "HV.sM.ra.J9.yi",
        "HV.sM.ra.J9.yi.R3.VJ.Er.eF.dp.om.fQ",
    );
}

#[test]
fn hiberella_auto_gen_test_192() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Dt.3A.mC.fn.bz.xY",
        "Dt.3A.mC.fn.bz.xY.iY.Wi.fb.1V.OJ.tu",
    );
}

#[test]
fn hiberella_auto_gen_test_193() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "WH.Cj.5Z.pY.B5.tN.Ju",
        "WH.Cj.5Z.pY.B5.tN.Ju.dV.wZ.fT.rr.fT",
    );
}

#[test]
fn hiberella_auto_gen_test_194() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "U3.9g.k1.Tc.OZ.We.oF.Hm",
        "U3.9g.k1.Tc.OZ.We.oF.Hm.v5.RL.nK.bw",
    );
}

#[test]
fn hiberella_auto_gen_test_195() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "jO.gA.hv.fD.JH.t9.lT.vs.8b",
        "jO.gA.hv.fD.JH.t9.lT.vs.8b.q6.xV.kc",
    );
}

#[test]
fn hiberella_auto_gen_test_196() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "ye.59.a7.i5.g7.xh.pF.6w.J6.hZ",
        "ye.59.a7.i5.g7.xh.pF.6w.J6.hZ.ol.Ra",
    );
}

#[test]
fn hiberella_auto_gen_test_197() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "cP.Ke.sf.4C.md.tp.HQ.8o.0L.iW.MJ",
        "cP.Ke.sf.4C.md.tp.HQ.8o.0L.iW.MJ.XT",
    );
}

#[test]
fn hiberella_auto_gen_test_198() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "tD.eu.S6.vr.Dv.ff.DL.92.ze.DS.Mu.bH",
        "tD.eu.S6.vr.Dv.ff.DL.92.ze.DS.Mu.bH",
    );
}

#[test]
fn hiberella_auto_gen_test_199() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "so", "so.1v.g7.nd.gN.2T.rp.Hp.BV.Z9.5T.XH.vS");
}

#[test]
fn hiberella_auto_gen_test_200() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Ac.rk", "Ac.rk.rB.eo.YE.34.GM.w7.zU.A2.dY.uo.ng");
}

#[test]
fn hiberella_auto_gen_test_201() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "KV.5r.ee", "KV.5r.ee.C9.l3.B7.Gq.Mg.8a.6u.i2.8k.AN");
}

#[test]
fn hiberella_auto_gen_test_202() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "5y.b7.yz.ur",
        "5y.b7.yz.ur.KF.z7.Sy.t4.SN.9T.Mp.TA.vb",
    );
}

#[test]
fn hiberella_auto_gen_test_203() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "9Z.AK.qH.cE.S5",
        "9Z.AK.qH.cE.S5.Qm.rZ.SF.OK.eB.eX.tc.sb",
    );
}

#[test]
fn hiberella_auto_gen_test_204() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "ci.cN.yN.gi.CW.qj",
        "ci.cN.yN.gi.CW.qj.mC.dB.Wk.jQ.xh.bj.pi",
    );
}

#[test]
fn hiberella_auto_gen_test_205() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "yE.hY.ZU.vg.JD.EO.pU",
        "yE.hY.ZU.vg.JD.EO.pU.si.6c.tQ.Ay.Kd.th",
    );
}

#[test]
fn hiberella_auto_gen_test_206() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Rx.hl.GW.y0.Mt.j1.1G.Rf",
        "Rx.hl.GW.y0.Mt.j1.1G.Rf.tf.nH.iJ.Ii.sz",
    );
}

#[test]
fn hiberella_auto_gen_test_207() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "gk.Zg.CU.dT.aU.OE.WQ.Gm.x6",
        "gk.Zg.CU.dT.aU.OE.WQ.Gm.x6.vJ.xO.jS.3x",
    );
}

#[test]
fn hiberella_auto_gen_test_208() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "So.Rk.cU.Z1.fm.MO.fY.N2.8u.ed",
        "So.Rk.cU.Z1.fm.MO.fY.N2.8u.ed.l8.Xf.JD",
    );
}

#[test]
fn hiberella_auto_gen_test_209() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Se.cD.gJ.7J.Ur.pf.N8.vv.NY.KU.bJ",
        "Se.cD.gJ.7J.Ur.pf.N8.vv.NY.KU.bJ.05.CR",
    );
}

#[test]
fn hiberella_auto_gen_test_210() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Ih.8C.MF.sh.oQ.gb.2L.0v.f4.5z.6J.vQ",
        "Ih.8C.MF.sh.oQ.gb.2L.0v.f4.5z.6J.vQ.zO",
    );
}

#[test]
fn hiberella_auto_gen_test_211() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "mG.zq.1u.qo.hh.sl.1O.vk.45.eF.HB.oY.dc",
        "mG.zq.1u.qo.hh.sl.1O.vk.45.eF.HB.oY.dc",
    );
}

#[test]
fn hiberella_auto_gen_test_212() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Lu", "Lu.2s.mq.m0.fn.te.Jn.ks.An.W4.8q.Ln.pI.zO");
}

#[test]
fn hiberella_auto_gen_test_213() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "y1.q7", "y1.q7.SF.Wl.gc.XZ.72.7v.2f.xl.HX.jw.DN.sU");
}

#[test]
fn hiberella_auto_gen_test_214() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "9m.sJ.Xm",
        "9m.sJ.Xm.DS.4L.M4.dB.KG.kq.P4.qE.FV.d5.T4",
    );
}

#[test]
fn hiberella_auto_gen_test_215() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Je.rQ.AK.H8",
        "Je.rQ.AK.H8.Rm.Lp.E3.cR.JP.DF.O5.5r.LI.7L",
    );
}

#[test]
fn hiberella_auto_gen_test_216() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "s0.PL.VW.fg.QJ",
        "s0.PL.VW.fg.QJ.Q3.qA.ZJ.Og.Zt.lT.h7.eP.Ft",
    );
}

#[test]
fn hiberella_auto_gen_test_217() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "RR.GM.o4.g6.wb.Jv",
        "RR.GM.o4.g6.wb.Jv.td.o4.zJ.cg.FS.mn.s2.A2",
    );
}

#[test]
fn hiberella_auto_gen_test_218() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "ee.bH.6I.Gb.UA.ng.w8",
        "ee.bH.6I.Gb.UA.ng.w8.AP.lM.7D.om.dH.TG.HA",
    );
}

#[test]
fn hiberella_auto_gen_test_219() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "rK.Yw.Uk.He.kY.FR.L8.Ob",
        "rK.Yw.Uk.He.kY.FR.L8.Ob.Pj.WG.J9.A0.XM.1r",
    );
}

#[test]
fn hiberella_auto_gen_test_220() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "D5.lF.Ws.RN.eZ.ry.hV.zs.94",
        "D5.lF.Ws.RN.eZ.ry.hV.zs.94.TQ.yJ.4u.bJ.Yx",
    );
}

#[test]
fn hiberella_auto_gen_test_221() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "l7.op.sX.qO.1g.B6.Yl.FJ.kr.If",
        "l7.op.sX.qO.1g.B6.Yl.FJ.kr.If.8I.bc.b1.0f",
    );
}

#[test]
fn hiberella_auto_gen_test_222() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "1M.x0.4k.uz.OU.Qx.Ie.Zi.EG.vr.5B",
        "1M.x0.4k.uz.OU.Qx.Ie.Zi.EG.vr.5B.uI.je.VG",
    );
}

#[test]
fn hiberella_auto_gen_test_223() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "45.kd.fe.ts.Ng.v7.ej.mO.2h.Kn.kV.w2",
        "45.kd.fe.ts.Ng.v7.ej.mO.2h.Kn.kV.w2.La.So",
    );
}

#[test]
fn hiberella_auto_gen_test_224() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "BK.uJ.qC.1Y.Nj.Ez.FG.Pr.wM.Df.oT.aH.8U",
        "BK.uJ.qC.1Y.Nj.Ez.FG.Pr.wM.Df.oT.aH.8U.qg",
    );
}

#[test]
fn hiberella_auto_gen_test_225() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "JO.Sb.JI.gv.8G.kd.2R.Dn.uB.qN.a9.iX.3S.Jy",
        "JO.Sb.JI.gv.8G.kd.2R.Dn.uB.qN.a9.iX.3S.Jy",
    );
}

#[test]
fn hiberella_auto_gen_test_226() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "o8", "o8.Hi.f3.l9.Dv.Cm.au.LV.Vc.12.ba.Fn.RD.dx.Jj");
}

#[test]
fn hiberella_auto_gen_test_227() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "tP.nb",
        "tP.nb.Qj.46.XS.s9.4D.id.Qv.IJ.v6.hi.QG.qV.wi",
    );
}

#[test]
fn hiberella_auto_gen_test_228() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "if.HL.UP",
        "if.HL.UP.Ze.OF.6Q.0J.x9.Cm.LU.Lc.TM.pQ.Z8.w2",
    );
}

#[test]
fn hiberella_auto_gen_test_229() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "0a.uu.QT.TX",
        "0a.uu.QT.TX.Lh.88.dP.b4.ef.Vs.4G.r1.CI.rr.q8",
    );
}

#[test]
fn hiberella_auto_gen_test_230() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "9U.BM.zC.xM.2I",
        "9U.BM.zC.xM.2I.gi.km.Vt.mN.y0.3D.sr.nr.Q2.Vt",
    );
}

#[test]
fn hiberella_auto_gen_test_231() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "4u.ds.Bp.Lc.Bd.j6",
        "4u.ds.Bp.Lc.Bd.j6.1g.xk.6l.N5.Nx.SW.aM.vW.zA",
    );
}

#[test]
fn hiberella_auto_gen_test_232() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "8G.tm.SZ.QU.56.0v.Rt",
        "8G.tm.SZ.QU.56.0v.Rt.ci.0q.PI.Xl.un.Sg.en.zW",
    );
}

#[test]
fn hiberella_auto_gen_test_233() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "l4.J3.AI.9z.VA.AD.yS.N6",
        "l4.J3.AI.9z.VA.AD.yS.N6.3j.de.oC.sz.iN.FW.pn",
    );
}

#[test]
fn hiberella_auto_gen_test_234() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "My.Pd.qi.2h.2P.iH.O9.uf.x4",
        "My.Pd.qi.2h.2P.iH.O9.uf.x4.cB.tG.Vx.ON.VK.V8",
    );
}

#[test]
fn hiberella_auto_gen_test_235() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "B9.9s.wq.Vw.H0.7I.5b.d0.JT.LZ",
        "B9.9s.wq.Vw.H0.7I.5b.d0.JT.LZ.4P.Y0.Fy.8R.qB",
    );
}

#[test]
fn hiberella_auto_gen_test_236() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "bk.hm.oA.70.cy.hc.Zo.MJ.pi.bE.n9",
        "bk.hm.oA.70.cy.hc.Zo.MJ.pi.bE.n9.fj.IW.xc.Qk",
    );
}

#[test]
fn hiberella_auto_gen_test_237() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "0m.W0.Ik.9p.07.ar.a1.qp.FI.b2.GZ.8W",
        "0m.W0.Ik.9p.07.ar.a1.qp.FI.b2.GZ.8W.SH.Rr.YZ",
    );
}

#[test]
fn hiberella_auto_gen_test_238() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "LR.Ap.fj.MT.20.Kw.lJ.Rf.tF.yW.VR.yw.K4",
        "LR.Ap.fj.MT.20.Kw.lJ.Rf.tF.yW.VR.yw.K4.pV.Rn",
    );
}

#[test]
fn hiberella_auto_gen_test_239() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Ve.xy.d8.za.3D.JO.Mu.PJ.oy.f1.Ro.GA.5W.Bp",
        "Ve.xy.d8.za.3D.JO.Mu.PJ.oy.f1.Ro.GA.5W.Bp.tK",
    );
}

#[test]
fn hiberella_auto_gen_test_240() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Pe.H9.fC.Ep.xK.1c.9s.1t.tu.In.4u.82.EG.dl.DK",
        "Pe.H9.fC.Ep.xK.1c.9s.1t.tu.In.4u.82.EG.dl.DK",
    );
}

#[test]
fn hiberella_auto_gen_test_241() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "7i", "7i");
}

#[test]
fn hiberella_auto_gen_test_242() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "vu", "vu.nc");
}

#[test]
fn hiberella_auto_gen_test_243() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "H1.Lz", "H1.Lz");
}

#[test]
fn hiberella_auto_gen_test_244() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "LX", "LX.RZ.v3");
}

#[test]
fn hiberella_auto_gen_test_245() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "2o.A8", "2o.A8.bB");
}

#[test]
fn hiberella_auto_gen_test_246() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "3h.g2.y3", "3h.g2.y3");
}

#[test]
fn hiberella_auto_gen_test_247() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "2J", "2J.zM.jj.AS");
}

#[test]
fn hiberella_auto_gen_test_248() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "cI.jZ", "cI.jZ.5O.bx");
}

#[test]
fn hiberella_auto_gen_test_249() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "FH.fw.X8", "FH.fw.X8.y6");
}

#[test]
fn hiberella_auto_gen_test_250() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Ex.pk.u5.PU", "Ex.pk.u5.PU");
}

#[test]
fn hiberella_auto_gen_test_251() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "oG", "oG.RY.g6.mu.NK");
}

#[test]
fn hiberella_auto_gen_test_252() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "ll.lB", "ll.lB.j3.j7.R2");
}

#[test]
fn hiberella_auto_gen_test_253() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "rA.JM.g6", "rA.JM.g6.VJ.1M");
}

#[test]
fn hiberella_auto_gen_test_254() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "2n.Sa.pZ.0H", "2n.Sa.pZ.0H.vI");
}

#[test]
fn hiberella_auto_gen_test_255() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "1M.J6.jN.xf.0e", "1M.J6.jN.xf.0e");
}

#[test]
fn hiberella_auto_gen_test_256() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "H4", "H4.x5.qr.JL.xe.Vd");
}

#[test]
fn hiberella_auto_gen_test_257() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "cW.Ro", "cW.Ro.Rp.IN.2z.Vz");
}

#[test]
fn hiberella_auto_gen_test_258() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "rw.9y.AR", "rw.9y.AR.tE.D2.bn");
}

#[test]
fn hiberella_auto_gen_test_259() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "gZ.tl.ME.d6", "gZ.tl.ME.d6.mb.6B");
}

#[test]
fn hiberella_auto_gen_test_260() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "64.xz.Xh.si.jl", "64.xz.Xh.si.jl.LL");
}

#[test]
fn hiberella_auto_gen_test_261() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "TB.2f.Fg.7Z.er.4c", "TB.2f.Fg.7Z.er.4c");
}

#[test]
fn hiberella_auto_gen_test_262() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "R3", "R3.RG.3B.xr.fQ.p7.bZ");
}

#[test]
fn hiberella_auto_gen_test_263() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "5C.QG", "5C.QG.Vj.xa.8n.tK.Jh");
}

#[test]
fn hiberella_auto_gen_test_264() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Gb.At.1R", "Gb.At.1R.Pt.7j.Fo.uG");
}

#[test]
fn hiberella_auto_gen_test_265() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "1o.hs.84.cw", "1o.hs.84.cw.62.QB.oa");
}

#[test]
fn hiberella_auto_gen_test_266() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "wF.Dp.hO.58.xg", "wF.Dp.hO.58.xg.aP.HH");
}

#[test]
fn hiberella_auto_gen_test_267() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Z1.Ji.YL.Qi.iZ.xc", "Z1.Ji.YL.Qi.iZ.xc.Hs");
}

#[test]
fn hiberella_auto_gen_test_268() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "So.42.rw.An.3y.2c.Rx", "So.42.rw.An.3y.2c.Rx");
}

#[test]
fn hiberella_auto_gen_test_269() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Gp", "Gp.Nh.F0.oM.16.KF.QF.tS");
}

#[test]
fn hiberella_auto_gen_test_270() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "RK.ou", "RK.ou.vb.zO.BR.08.gS.Y6");
}

#[test]
fn hiberella_auto_gen_test_271() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "hp.FS.pm", "hp.FS.pm.1O.72.rP.vv.M8");
}

#[test]
fn hiberella_auto_gen_test_272() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "x2.0g.Hu.b2", "x2.0g.Hu.b2.la.dZ.md.YT");
}

#[test]
fn hiberella_auto_gen_test_273() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "2W.oe.bX.8u.tA", "2W.oe.bX.8u.tA.Xt.YB.tW");
}

#[test]
fn hiberella_auto_gen_test_274() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "cn.S5.XD.QN.5c.yn", "cn.S5.XD.QN.5c.yn.qd.3Z");
}

#[test]
fn hiberella_auto_gen_test_275() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "5Y.oI.B3.WY.oe.xz.Ue", "5Y.oI.B3.WY.oe.xz.Ue.9D");
}

#[test]
fn hiberella_auto_gen_test_276() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "oQ.Ba.kA.yM.WU.8L.29.dn", "oQ.Ba.kA.yM.WU.8L.29.dn");
}

#[test]
fn hiberella_auto_gen_test_277() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "S6", "S6.1o.h2.dI.Cu.Qe.5u.B1.CG");
}

#[test]
fn hiberella_auto_gen_test_278() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Jr.h8", "Jr.h8.B0.VK.kA.X9.zR.35.Yb");
}

#[test]
fn hiberella_auto_gen_test_279() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "UK.87.JT", "UK.87.JT.v4.2A.U9.CH.Su.am");
}

#[test]
fn hiberella_auto_gen_test_280() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Mo.1I.je.r4", "Mo.1I.je.r4.5k.EV.hd.hc.iV");
}

#[test]
fn hiberella_auto_gen_test_281() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "3y.9x.Vl.h0.fi", "3y.9x.Vl.h0.fi.5F.5i.kf.G3");
}

#[test]
fn hiberella_auto_gen_test_282() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Iw.C1.SV.PD.R9.CS", "Iw.C1.SV.PD.R9.CS.lx.hx.Ea");
}

#[test]
fn hiberella_auto_gen_test_283() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "nJ.tR.tO.aV.jD.pj.L9", "nJ.tR.tO.aV.jD.pj.L9.zs.C5");
}

#[test]
fn hiberella_auto_gen_test_284() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "x5.X9.GL.bG.TV.Di.TP.HM",
        "x5.X9.GL.bG.TV.Di.TP.HM.ci",
    );
}

#[test]
fn hiberella_auto_gen_test_285() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "3m.Px.ih.K5.gO.im.8w.QE.YC",
        "3m.Px.ih.K5.gO.im.8w.QE.YC",
    );
}

#[test]
fn hiberella_auto_gen_test_286() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "SI", "SI.Aw.nU.Pi.B6.M9.jl.9u.uf.dC");
}

#[test]
fn hiberella_auto_gen_test_287() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "eH.HZ", "eH.HZ.h0.A3.WT.B9.NT.et.eg.fW");
}

#[test]
fn hiberella_auto_gen_test_288() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "gR.Yn.HT", "gR.Yn.HT.SC.sC.WR.Uw.76.SS.36");
}

#[test]
fn hiberella_auto_gen_test_289() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Ca.yK.6e.BC", "Ca.yK.6e.BC.mJ.iI.Vy.Tl.je.lL");
}

#[test]
fn hiberella_auto_gen_test_290() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "T5.WF.A8.CO.Jb", "T5.WF.A8.CO.Jb.hR.Co.5l.X1.ZX");
}

#[test]
fn hiberella_auto_gen_test_291() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "nD.B9.MJ.U0.MN.PJ", "nD.B9.MJ.U0.MN.PJ.Pn.CQ.Jn.5K");
}

#[test]
fn hiberella_auto_gen_test_292() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "ZE.xc.nc.KS.9j.lc.Hf",
        "ZE.xc.nc.KS.9j.lc.Hf.ac.Sy.Nj",
    );
}

#[test]
fn hiberella_auto_gen_test_293() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "QL.1i.3k.ZO.AF.rA.EA.Ew",
        "QL.1i.3k.ZO.AF.rA.EA.Ew.Vj.NY",
    );
}

#[test]
fn hiberella_auto_gen_test_294() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "jr.w7.5V.eS.Hm.V7.a9.7n.OI",
        "jr.w7.5V.eS.Hm.V7.a9.7n.OI.z8",
    );
}

#[test]
fn hiberella_auto_gen_test_295() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "KV.A0.Ms.tn.sv.I4.O0.Uq.kI.jC",
        "KV.A0.Ms.tn.sv.I4.O0.Uq.kI.jC",
    );
}

#[test]
fn hiberella_auto_gen_test_296() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Ex", "Ex.Ku.Xe.Uy.wJ.nQ.s3.Yb.vM.nt.bd");
}

#[test]
fn hiberella_auto_gen_test_297() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "4z.nn", "4z.nn.8i.8m.5i.YI.lC.bK.hl.Jz.y4");
}

#[test]
fn hiberella_auto_gen_test_298() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "NF.I7.gp", "NF.I7.gp.E1.iS.Q4.50.0u.9y.uN.ep");
}

#[test]
fn hiberella_auto_gen_test_299() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "pZ.ud.WP.fN", "pZ.ud.WP.fN.tm.zK.J8.7i.wu.qj.PQ");
}

#[test]
fn hiberella_auto_gen_test_300() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "O0.dv.vI.60.wM", "O0.dv.vI.60.wM.bA.yE.Jb.e6.Lp.Pz");
}

#[test]
fn hiberella_auto_gen_test_301() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "j3.x7.S4.8o.4v.Be",
        "j3.x7.S4.8o.4v.Be.VQ.TG.8f.2k.LH",
    );
}

#[test]
fn hiberella_auto_gen_test_302() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "OQ.bB.yr.4E.Jb.0t.cn",
        "OQ.bB.yr.4E.Jb.0t.cn.9c.zE.oh.y1",
    );
}

#[test]
fn hiberella_auto_gen_test_303() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "GN.5V.Gl.Xy.6i.IQ.p8.Aq",
        "GN.5V.Gl.Xy.6i.IQ.p8.Aq.HX.Vr.5I",
    );
}

#[test]
fn hiberella_auto_gen_test_304() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "vP.QL.gZ.bU.G0.rz.Mb.9z.Bb",
        "vP.QL.gZ.bU.G0.rz.Mb.9z.Bb.T0.xJ",
    );
}

#[test]
fn hiberella_auto_gen_test_305() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "1u.YW.ui.b5.wD.bK.uC.N3.qw.7e",
        "1u.YW.ui.b5.wD.bK.uC.N3.qw.7e.wM",
    );
}

#[test]
fn hiberella_auto_gen_test_306() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "6b.pf.Fb.2a.ch.gG.7y.Oc.f0.WP.Ku",
        "6b.pf.Fb.2a.ch.gG.7y.Oc.f0.WP.Ku",
    );
}

#[test]
fn hiberella_auto_gen_test_307() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "98", "98.TO.JZ.b0.Ax.ZV.z3.Z9.bf.UQ.DS.Cq");
}

#[test]
fn hiberella_auto_gen_test_308() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "R4.D2", "R4.D2.ZN.DB.WD.re.rI.3D.V7.5h.Yq.dc");
}

#[test]
fn hiberella_auto_gen_test_309() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "dO.Df.7q", "dO.Df.7q.Py.Ue.eH.xR.Ro.mg.rD.oJ.U1");
}

#[test]
fn hiberella_auto_gen_test_310() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "y1.w2.yp.GX", "y1.w2.yp.GX.qR.Ua.nl.pM.qQ.IQ.J4.pG");
}

#[test]
fn hiberella_auto_gen_test_311() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "47.fG.3K.Ot.5z",
        "47.fG.3K.Ot.5z.2d.ra.XM.Rb.ay.dU.rf",
    );
}

#[test]
fn hiberella_auto_gen_test_312() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "sA.HR.ES.mw.Bj.kv",
        "sA.HR.ES.mw.Bj.kv.eK.7W.cq.1S.RW.tn",
    );
}

#[test]
fn hiberella_auto_gen_test_313() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Jk.xu.TU.Pb.SC.nN.MW",
        "Jk.xu.TU.Pb.SC.nN.MW.ti.4I.bc.ze.kO",
    );
}

#[test]
fn hiberella_auto_gen_test_314() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "HD.Mw.qW.qD.7a.hO.Jm.jD",
        "HD.Mw.qW.qD.7a.hO.Jm.jD.v3.Xh.nR.dN",
    );
}

#[test]
fn hiberella_auto_gen_test_315() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "HC.I4.sw.0a.7f.02.c1.n1.1N",
        "HC.I4.sw.0a.7f.02.c1.n1.1N.gL.8Q.LW",
    );
}

#[test]
fn hiberella_auto_gen_test_316() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "up.SF.Ef.xi.EE.r6.Zg.TV.4N.V4",
        "up.SF.Ef.xi.EE.r6.Zg.TV.4N.V4.lY.Yl",
    );
}

#[test]
fn hiberella_auto_gen_test_317() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "iV.0c.kL.Pc.y4.WT.MU.Fv.N8.Xj.xc",
        "iV.0c.kL.Pc.y4.WT.MU.Fv.N8.Xj.xc.Jd",
    );
}

#[test]
fn hiberella_auto_gen_test_318() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "bV.GQ.KB.5C.Y3.al.Xy.OF.JS.aX.9v.ZA",
        "bV.GQ.KB.5C.Y3.al.Xy.OF.JS.aX.9v.ZA",
    );
}

#[test]
fn hiberella_auto_gen_test_319() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "kO", "kO.4E.Jn.FV.Ko.KP.oC.uV.59.Aj.xS.MQ.7B");
}

#[test]
fn hiberella_auto_gen_test_320() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "a6.Dd", "a6.Dd.LO.vd.LU.X4.GY.9O.eD.X0.nq.Es.j2");
}

#[test]
fn hiberella_auto_gen_test_321() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "fD.OF.L1", "fD.OF.L1.cn.yF.Fw.n2.BJ.BJ.KZ.gz.L1.qx");
}

#[test]
fn hiberella_auto_gen_test_322() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "i7.3l.Ye.Ov",
        "i7.3l.Ye.Ov.JP.RL.nt.xZ.HL.zd.Y3.eC.Np",
    );
}

#[test]
fn hiberella_auto_gen_test_323() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Bv.mo.mD.aY.2I",
        "Bv.mo.mD.aY.2I.Cw.7U.TD.1z.PH.fO.CG.MO",
    );
}

#[test]
fn hiberella_auto_gen_test_324() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "RF.wM.5C.oF.hD.qR",
        "RF.wM.5C.oF.hD.qR.VJ.Lo.yT.Gf.yx.m2.gk",
    );
}

#[test]
fn hiberella_auto_gen_test_325() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "BU.1Z.57.ct.H3.is.Yt",
        "BU.1Z.57.ct.H3.is.Yt.b0.wh.7Q.8F.y2.qM",
    );
}

#[test]
fn hiberella_auto_gen_test_326() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "9D.a5.GP.nB.tJ.k1.7E.xj",
        "9D.a5.GP.nB.tJ.k1.7E.xj.rS.TH.L3.0t.o2",
    );
}

#[test]
fn hiberella_auto_gen_test_327() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "h4.fa.Vf.e1.We.JK.p4.af.wK",
        "h4.fa.Vf.e1.We.JK.p4.af.wK.GL.kn.tX.GD",
    );
}

#[test]
fn hiberella_auto_gen_test_328() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "XM.cZ.Qx.1T.Yn.fh.MW.WK.OY.Ga",
        "XM.cZ.Qx.1T.Yn.fh.MW.WK.OY.Ga.fY.Sh.7Q",
    );
}

#[test]
fn hiberella_auto_gen_test_329() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Uc.b8.sF.v9.nN.oK.bf.Fj.22.Ja.K3",
        "Uc.b8.sF.v9.nN.oK.bf.Fj.22.Ja.K3.rD.a1",
    );
}

#[test]
fn hiberella_auto_gen_test_330() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "cb.2T.kI.fO.pV.aX.VS.2t.Pe.Db.x2.8z",
        "cb.2T.kI.fO.pV.aX.VS.2t.Pe.Db.x2.8z.1b",
    );
}

#[test]
fn hiberella_auto_gen_test_331() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "wV.it.iZ.oD.1q.m9.ap.PP.V8.FD.Xf.bf.yR",
        "wV.it.iZ.oD.1q.m9.ap.PP.V8.FD.Xf.bf.yR",
    );
}

#[test]
fn hiberella_auto_gen_test_332() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "u7", "u7.Sj.0u.lh.Mk.5E.40.Lb.Rt.DS.NA.ra.wF.PI");
}

#[test]
fn hiberella_auto_gen_test_333() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "4d.qx", "4d.qx.bx.6n.BL.nv.0m.iz.jX.V7.a7.mO.G7.gT");
}

#[test]
fn hiberella_auto_gen_test_334() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "u1.jM.BF",
        "u1.jM.BF.tg.hn.Jh.KH.BI.Vy.nV.uj.Kg.Ur.wQ",
    );
}

#[test]
fn hiberella_auto_gen_test_335() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "TZ.d6.WB.t7",
        "TZ.d6.WB.t7.q0.ta.Bx.HI.nB.yI.HZ.YH.6T.VQ",
    );
}

#[test]
fn hiberella_auto_gen_test_336() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Q7.9J.DQ.A0.vf",
        "Q7.9J.DQ.A0.vf.HR.NI.nD.bt.Dt.sA.mN.y8.wP",
    );
}

#[test]
fn hiberella_auto_gen_test_337() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "XE.aY.md.xi.86.uL",
        "XE.aY.md.xi.86.uL.Gz.z3.is.96.zJ.Cv.we.BC",
    );
}

#[test]
fn hiberella_auto_gen_test_338() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Eu.br.vx.6P.cF.dA.DK",
        "Eu.br.vx.6P.cF.dA.DK.e0.qE.86.nJ.EM.2v.US",
    );
}

#[test]
fn hiberella_auto_gen_test_339() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "PJ.ic.wR.17.WW.pz.YA.TY",
        "PJ.ic.wR.17.WW.pz.YA.TY.I0.V2.9m.wq.DE.4i",
    );
}

#[test]
fn hiberella_auto_gen_test_340() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "IZ.Vl.jT.nr.5V.Mr.nB.Gh.cA",
        "IZ.Vl.jT.nr.5V.Mr.nB.Gh.cA.5I.AG.U6.TS.ha",
    );
}

#[test]
fn hiberella_auto_gen_test_341() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "6M.jQ.7q.nK.WE.f3.Dw.wU.DN.lj",
        "6M.jQ.7q.nK.WE.f3.Dw.wU.DN.lj.4H.pW.DI.UI",
    );
}

#[test]
fn hiberella_auto_gen_test_342() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Pu.E4.QY.f3.7i.s1.TC.H3.Vf.wi.3Y",
        "Pu.E4.QY.f3.7i.s1.TC.H3.Vf.wi.3Y.b2.L8.6X",
    );
}

#[test]
fn hiberella_auto_gen_test_343() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "jn.zx.rX.FX.yy.6y.eO.jL.XS.C0.FR.x2",
        "jn.zx.rX.FX.yy.6y.eO.jL.XS.C0.FR.x2.ed.m6",
    );
}

#[test]
fn hiberella_auto_gen_test_344() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "mL.aB.IZ.Pb.YE.4r.wZ.Pw.Qh.du.I3.8S.sw",
        "mL.aB.IZ.Pb.YE.4r.wZ.Pw.Qh.du.I3.8S.sw.bd",
    );
}

#[test]
fn hiberella_auto_gen_test_345() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "17.ym.Mm.8F.CY.S0.QM.aT.7n.Ja.Hb.Qc.PI.zj",
        "17.ym.Mm.8F.CY.S0.QM.aT.7n.Ja.Hb.Qc.PI.zj",
    );
}

#[test]
fn hiberella_auto_gen_test_346() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "dh", "dh.L9.PS.ka.tW.0J.f8.8u.t5.AX.Sy.0k.Xs.on.cK");
}

#[test]
fn hiberella_auto_gen_test_347() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Zn.Xs",
        "Zn.Xs.sb.Ge.wf.hH.NB.6m.C9.CW.LC.o6.iO.4y.DG",
    );
}

#[test]
fn hiberella_auto_gen_test_348() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "y9.hg.ha",
        "y9.hg.ha.8q.O6.Eg.mE.lz.Oq.ci.q2.CO.f8.hr.tA",
    );
}

#[test]
fn hiberella_auto_gen_test_349() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "UV.nS.T3.Dq",
        "UV.nS.T3.Dq.kv.co.hq.nC.BS.KM.zM.xJ.GW.cF.T0",
    );
}

#[test]
fn hiberella_auto_gen_test_350() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "x8.g7.Ej.M2.6k",
        "x8.g7.Ej.M2.6k.iL.WA.Sn.X7.sl.Jf.wC.Mb.dn.mf",
    );
}

#[test]
fn hiberella_auto_gen_test_351() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Tr.Kr.p3.Ld.Dt.TB",
        "Tr.Kr.p3.Ld.Dt.TB.zE.cN.ln.DB.po.x9.sp.3w.uj",
    );
}

#[test]
fn hiberella_auto_gen_test_352() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Fs.Yl.MN.j3.Ts.NY.UN",
        "Fs.Yl.MN.j3.Ts.NY.UN.xm.6V.RX.Lz.1J.Wl.Rb.3I",
    );
}

#[test]
fn hiberella_auto_gen_test_353() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "yg.eu.5q.LA.Xy.U4.tf.f8",
        "yg.eu.5q.LA.Xy.U4.tf.f8.Uu.Jl.Hk.Ub.ac.wU.ta",
    );
}

#[test]
fn hiberella_auto_gen_test_354() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Jr.z1.dK.D5.fu.Tq.FK.Ur.65",
        "Jr.z1.dK.D5.fu.Tq.FK.Ur.65.t0.ox.2U.t4.sS.J4",
    );
}

#[test]
fn hiberella_auto_gen_test_355() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "e7.z4.4D.ld.aj.R7.wC.UO.rM.ig",
        "e7.z4.4D.ld.aj.R7.wC.UO.rM.ig.eY.uX.A4.nW.15",
    );
}

#[test]
fn hiberella_auto_gen_test_356() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "LZ.62.oZ.Ia.LR.EO.BM.aO.Sm.5h.QA",
        "LZ.62.oZ.Ia.LR.EO.BM.aO.Sm.5h.QA.nS.lj.rb.5a",
    );
}

#[test]
fn hiberella_auto_gen_test_357() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "7z.kn.RI.5I.oG.Gw.Vo.SC.r1.2l.5s.Ln",
        "7z.kn.RI.5I.oG.Gw.Vo.SC.r1.2l.5s.Ln.8P.lP.t1",
    );
}

#[test]
fn hiberella_auto_gen_test_358() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "vw.Jf.68.hy.Uh.i8.p5.wF.ft.Lj.mi.T9.im",
        "vw.Jf.68.hy.Uh.i8.p5.wF.ft.Lj.mi.T9.im.l1.iI",
    );
}

#[test]
fn hiberella_auto_gen_test_359() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "3r.Pl.Rz.2P.kr.ae.XQ.mR.HC.S6.pB.kd.Cw.rS",
        "3r.Pl.Rz.2P.kr.ae.XQ.mR.HC.S6.pB.kd.Cw.rS.bz",
    );
}

#[test]
fn hiberella_auto_gen_test_360() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "5j.dq.zo.ya.ZF.6m.Gq.kQ.l0.HR.Zp.5N.jU.8y.M0",
        "5j.dq.zo.ya.ZF.6m.Gq.kQ.l0.HR.Zp.5N.jU.8y.M0",
    );
}

#[test]
fn hiberella_auto_gen_test_361() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Md", "Md");
}

#[test]
fn hiberella_auto_gen_test_362() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "WN", "WN.kq");
}

#[test]
fn hiberella_auto_gen_test_363() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "qv.RK", "qv.RK");
}

#[test]
fn hiberella_auto_gen_test_364() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "5V", "5V.Iz.vM");
}

#[test]
fn hiberella_auto_gen_test_365() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "tO.mW", "tO.mW.S4");
}

#[test]
fn hiberella_auto_gen_test_366() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "63.Ke.bt", "63.Ke.bt");
}

#[test]
fn hiberella_auto_gen_test_367() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "LB", "LB.f8.FP.wX");
}

#[test]
fn hiberella_auto_gen_test_368() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "sD.fC", "sD.fC.hk.eM");
}

#[test]
fn hiberella_auto_gen_test_369() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "nx.nX.Q2", "nx.nX.Q2.9A");
}

#[test]
fn hiberella_auto_gen_test_370() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "6v.Gs.zm.8v", "6v.Gs.zm.8v");
}

#[test]
fn hiberella_auto_gen_test_371() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "eC", "eC.2t.AM.Fe.vc");
}

#[test]
fn hiberella_auto_gen_test_372() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "kK.sU", "kK.sU.W3.tF.gx");
}

#[test]
fn hiberella_auto_gen_test_373() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "vu.fO.nQ", "vu.fO.nQ.N3.HC");
}

#[test]
fn hiberella_auto_gen_test_374() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "T8.UA.DN.r1", "T8.UA.DN.r1.DY");
}

#[test]
fn hiberella_auto_gen_test_375() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "yf.sR.29.hR.dR", "yf.sR.29.hR.dR");
}

#[test]
fn hiberella_auto_gen_test_376() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Lr", "Lr.0Q.vm.89.ad.hk");
}

#[test]
fn hiberella_auto_gen_test_377() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Xk.xA", "Xk.xA.FR.Zl.ZH.Cf");
}

#[test]
fn hiberella_auto_gen_test_378() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Qq.FP.V9", "Qq.FP.V9.Ax.NG.Vo");
}

#[test]
fn hiberella_auto_gen_test_379() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "WA.Ll.0u.qZ", "WA.Ll.0u.qZ.bn.Es");
}

#[test]
fn hiberella_auto_gen_test_380() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Tc.KK.E0.bV.jG", "Tc.KK.E0.bV.jG.2i");
}

#[test]
fn hiberella_auto_gen_test_381() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "c3.m7.xn.KT.xa.KG", "c3.m7.xn.KT.xa.KG");
}

#[test]
fn hiberella_auto_gen_test_382() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "aQ", "aQ.15.o2.Dw.ug.Fb.07");
}

#[test]
fn hiberella_auto_gen_test_383() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "h1.hV", "h1.hV.OH.zO.By.pM.9t");
}

#[test]
fn hiberella_auto_gen_test_384() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "C5.WM.tn", "C5.WM.tn.Tb.M6.U4.jl");
}

#[test]
fn hiberella_auto_gen_test_385() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Kd.3Q.nd.kR", "Kd.3Q.nd.kR.WV.jg.Uh");
}

#[test]
fn hiberella_auto_gen_test_386() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "C0.N3.YF.ZO.2m", "C0.N3.YF.ZO.2m.Da.7l");
}

#[test]
fn hiberella_auto_gen_test_387() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "ZC.To.pH.Rp.ro.0j", "ZC.To.pH.Rp.ro.0j.zh");
}

#[test]
fn hiberella_auto_gen_test_388() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "0o.mE.Fx.WG.zP.33.7u", "0o.mE.Fx.WG.zP.33.7u");
}

#[test]
fn hiberella_auto_gen_test_389() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "IO", "IO.Jz.aD.fK.eY.SD.zE.rB");
}

#[test]
fn hiberella_auto_gen_test_390() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "PL.t1", "PL.t1.j0.pS.Ms.2g.SM.Wq");
}

#[test]
fn hiberella_auto_gen_test_391() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "pq.Zh.u7", "pq.Zh.u7.mv.FB.r2.iC.IO");
}

#[test]
fn hiberella_auto_gen_test_392() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "ta.pi.8O.4s", "ta.pi.8O.4s.0o.6E.Dq.YU");
}

#[test]
fn hiberella_auto_gen_test_393() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "4r.KE.Gv.eB.KA", "4r.KE.Gv.eB.KA.vp.cm.VB");
}

#[test]
fn hiberella_auto_gen_test_394() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "nn.ZO.9L.rE.wx.lB", "nn.ZO.9L.rE.wx.lB.Eo.t7");
}

#[test]
fn hiberella_auto_gen_test_395() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "qn.bO.QH.dz.BZ.Cs.DG", "qn.bO.QH.dz.BZ.Cs.DG.5g");
}

#[test]
fn hiberella_auto_gen_test_396() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "YY.9C.Cn.Nt.Vy.V0.BP.1I", "YY.9C.Cn.Nt.Vy.V0.BP.1I");
}

#[test]
fn hiberella_auto_gen_test_397() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Hd", "Hd.fq.5v.qR.mf.Du.5Y.py.kf");
}

#[test]
fn hiberella_auto_gen_test_398() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "s2.V1", "s2.V1.i4.To.LG.9G.iJ.5o.Dt");
}

#[test]
fn hiberella_auto_gen_test_399() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Tr.yL.cv", "Tr.yL.cv.kL.d9.5o.ak.vt.zO");
}

#[test]
fn hiberella_auto_gen_test_400() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "rr.u2.fC.Rm", "rr.u2.fC.Rm.Sx.Pl.VD.hl.qt");
}

#[test]
fn hiberella_auto_gen_test_401() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "0Q.tJ.bd.ou.SS", "0Q.tJ.bd.ou.SS.vE.GT.EV.NF");
}

#[test]
fn hiberella_auto_gen_test_402() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "vu.ZF.rm.JP.Gf.QT", "vu.ZF.rm.JP.Gf.QT.km.4C.e9");
}

#[test]
fn hiberella_auto_gen_test_403() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "xL.g6.jY.eX.QN.Aw.uX", "xL.g6.jY.eX.QN.Aw.uX.Ir.Zc");
}

#[test]
fn hiberella_auto_gen_test_404() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "DC.hx.96.xJ.Ms.0w.wS.xt",
        "DC.hx.96.xJ.Ms.0w.wS.xt.cp",
    );
}

#[test]
fn hiberella_auto_gen_test_405() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "ue.bi.9K.oU.F6.RP.Yy.0J.5G",
        "ue.bi.9K.oU.F6.RP.Yy.0J.5G",
    );
}

#[test]
fn hiberella_auto_gen_test_406() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "RU", "RU.Ae.c6.dc.f2.7v.Bh.X1.bW.jq");
}

#[test]
fn hiberella_auto_gen_test_407() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "3k.cJ", "3k.cJ.W7.sJ.2w.Lv.hw.GH.Yu.2z");
}

#[test]
fn hiberella_auto_gen_test_408() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Ws.A7.ih", "Ws.A7.ih.Z6.IT.97.4k.LB.fB.v6");
}

#[test]
fn hiberella_auto_gen_test_409() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "E5.dM.L5.af", "E5.dM.L5.af.r1.iN.M4.Xb.Af.y6");
}

#[test]
fn hiberella_auto_gen_test_410() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "pG.yO.mr.Pj.lA", "pG.yO.mr.Pj.lA.Hm.dy.NZ.Py.th");
}

#[test]
fn hiberella_auto_gen_test_411() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "U8.Ee.Bb.2x.tD.kw", "U8.Ee.Bb.2x.tD.kw.8c.Hl.Ea.ZO");
}

#[test]
fn hiberella_auto_gen_test_412() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "lr.ln.N1.Sq.ec.YI.s9",
        "lr.ln.N1.Sq.ec.YI.s9.vF.4d.R6",
    );
}

#[test]
fn hiberella_auto_gen_test_413() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "og.XV.tz.Wx.2e.cu.t8.Dk",
        "og.XV.tz.Wx.2e.cu.t8.Dk.FH.2a",
    );
}

#[test]
fn hiberella_auto_gen_test_414() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "G8.g4.8q.jU.1v.sA.mu.Zf.m5",
        "G8.g4.8q.jU.1v.sA.mu.Zf.m5.na",
    );
}

#[test]
fn hiberella_auto_gen_test_415() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "yJ.sG.ok.7A.MY.Ub.2W.3p.ZE.zk",
        "yJ.sG.ok.7A.MY.Ub.2W.3p.ZE.zk",
    );
}

#[test]
fn hiberella_auto_gen_test_416() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "GR", "GR.GE.Z0.oi.xT.EY.0h.L3.6g.j1.k6");
}

#[test]
fn hiberella_auto_gen_test_417() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "NC.10", "NC.10.rS.0A.rL.Qb.F3.R2.FX.AU.4p");
}

#[test]
fn hiberella_auto_gen_test_418() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "PV.67.By", "PV.67.By.Jp.X3.ZK.jh.wL.sq.Us.Lh");
}

#[test]
fn hiberella_auto_gen_test_419() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "4s.6f.v4.aK", "4s.6f.v4.aK.MG.V4.ir.mi.MJ.Db.fS");
}

#[test]
fn hiberella_auto_gen_test_420() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Dd.gF.1A.iI.1z", "Dd.gF.1A.iI.1z.HU.IS.hm.4x.rn.ff");
}

#[test]
fn hiberella_auto_gen_test_421() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "33.bm.Fe.kg.Ux.dU",
        "33.bm.Fe.kg.Ux.dU.oW.wW.PA.Yq.4A",
    );
}

#[test]
fn hiberella_auto_gen_test_422() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "8b.E2.qL.tU.TZ.uB.kY",
        "8b.E2.qL.tU.TZ.uB.kY.uj.T2.mP.XW",
    );
}

#[test]
fn hiberella_auto_gen_test_423() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "mK.kI.8N.5R.Em.fa.BY.Jr",
        "mK.kI.8N.5R.Em.fa.BY.Jr.zS.QW.xr",
    );
}

#[test]
fn hiberella_auto_gen_test_424() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "qw.NJ.6T.4x.cW.zS.Vl.WA.Ct",
        "qw.NJ.6T.4x.cW.zS.Vl.WA.Ct.G6.Bk",
    );
}

#[test]
fn hiberella_auto_gen_test_425() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Vr.G6.dL.5C.Zr.lH.Tf.9U.Ig.sG",
        "Vr.G6.dL.5C.Zr.lH.Tf.9U.Ig.sG.dp",
    );
}

#[test]
fn hiberella_auto_gen_test_426() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Pw.5r.jx.9A.Zh.XF.Wk.UK.LL.WQ.jP",
        "Pw.5r.jx.9A.Zh.XF.Wk.UK.LL.WQ.jP",
    );
}

#[test]
fn hiberella_auto_gen_test_427() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "l3", "l3.2J.0A.vR.un.KK.JT.OF.Ch.Mo.1T.lH");
}

#[test]
fn hiberella_auto_gen_test_428() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "rj.yN", "rj.yN.gO.B8.so.AE.Cq.F2.Ot.T1.wy.Y7");
}

#[test]
fn hiberella_auto_gen_test_429() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "s0.HB.nQ", "s0.HB.nQ.We.7d.oG.1S.Zs.vy.Zj.QS.5M");
}

#[test]
fn hiberella_auto_gen_test_430() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "JA.wJ.mz.WA", "JA.wJ.mz.WA.6T.p1.PY.pK.xI.CA.3Y.h5");
}

#[test]
fn hiberella_auto_gen_test_431() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "8x.Ui.Kv.LY.px",
        "8x.Ui.Kv.LY.px.3l.QU.Dt.2k.u9.fJ.8n",
    );
}

#[test]
fn hiberella_auto_gen_test_432() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "2U.7g.96.oh.Px.4H",
        "2U.7g.96.oh.Px.4H.7d.Hk.8I.3X.x7.X1",
    );
}

#[test]
fn hiberella_auto_gen_test_433() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "tB.4j.d0.iQ.aw.7O.5c",
        "tB.4j.d0.iQ.aw.7O.5c.Du.Ck.S1.kV.7u",
    );
}

#[test]
fn hiberella_auto_gen_test_434() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "W1.lK.wb.I5.LG.nI.AP.wL",
        "W1.lK.wb.I5.LG.nI.AP.wL.RZ.mg.rn.lF",
    );
}

#[test]
fn hiberella_auto_gen_test_435() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "wD.kH.my.9e.Nx.Y9.hR.87.lO",
        "wD.kH.my.9e.Nx.Y9.hR.87.lO.oR.TZ.A0",
    );
}

#[test]
fn hiberella_auto_gen_test_436() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "0j.c9.ol.hh.YT.bI.1J.np.fV.lg",
        "0j.c9.ol.hh.YT.bI.1J.np.fV.lg.Og.W6",
    );
}

#[test]
fn hiberella_auto_gen_test_437() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "I5.jq.iu.jc.IN.Bf.fC.qa.vl.hK.OD",
        "I5.jq.iu.jc.IN.Bf.fC.qa.vl.hK.OD.l9",
    );
}

#[test]
fn hiberella_auto_gen_test_438() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "ya.cg.NR.WW.sr.Mf.9q.kq.G7.BB.zK.AD",
        "ya.cg.NR.WW.sr.Mf.9q.kq.G7.BB.zK.AD",
    );
}

#[test]
fn hiberella_auto_gen_test_439() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "e9", "e9.Of.D2.ic.Or.GJ.I8.2N.Jt.bO.PY.nW.wV");
}

#[test]
fn hiberella_auto_gen_test_440() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "7H.2a", "7H.2a.3R.9E.xI.Qb.BY.jj.UB.1y.cL.TD.z6");
}

#[test]
fn hiberella_auto_gen_test_441() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Ms.aO.52", "Ms.aO.52.wo.8q.Hy.fg.FY.pY.7R.f0.4U.E9");
}

#[test]
fn hiberella_auto_gen_test_442() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "RZ.NL.I7.fo",
        "RZ.NL.I7.fo.VZ.v9.WG.lk.dC.kf.qY.ln.Wx",
    );
}

#[test]
fn hiberella_auto_gen_test_443() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "e1.rn.gE.Z2.us",
        "e1.rn.gE.Z2.us.Au.KE.cF.Jk.vu.ml.Zi.pS",
    );
}

#[test]
fn hiberella_auto_gen_test_444() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "UZ.oZ.Zb.fI.hQ.mP",
        "UZ.oZ.Zb.fI.hQ.mP.s4.9t.mr.1z.bc.dv.Rk",
    );
}

#[test]
fn hiberella_auto_gen_test_445() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "nm.jI.Je.SV.Om.mM.mv",
        "nm.jI.Je.SV.Om.mM.mv.8H.Gb.GZ.QU.H3.ck",
    );
}

#[test]
fn hiberella_auto_gen_test_446() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "58.FY.ZY.ch.LL.Ie.wI.VL",
        "58.FY.ZY.ch.LL.Ie.wI.VL.Jo.7n.yO.9X.yS",
    );
}

#[test]
fn hiberella_auto_gen_test_447() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "yW.7S.SD.iQ.vS.Z2.ts.gg.Oq",
        "yW.7S.SD.iQ.vS.Z2.ts.gg.Oq.Se.kW.Rd.Q7",
    );
}

#[test]
fn hiberella_auto_gen_test_448() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "U8.Le.al.2a.QW.9A.YO.bp.BF.o0",
        "U8.Le.al.2a.QW.9A.YO.bp.BF.o0.Zz.T8.1L",
    );
}

#[test]
fn hiberella_auto_gen_test_449() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "G9.L6.QI.yY.0V.ny.70.JE.hr.fX.6z",
        "G9.L6.QI.yY.0V.ny.70.JE.hr.fX.6z.vl.Tq",
    );
}

#[test]
fn hiberella_auto_gen_test_450() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "f0.qr.f2.m2.Si.mj.0r.3Y.GR.r5.tx.MY",
        "f0.qr.f2.m2.Si.mj.0r.3Y.GR.r5.tx.MY.J4",
    );
}

#[test]
fn hiberella_auto_gen_test_451() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "oc.5O.J1.ct.Rh.mS.Xf.aI.hv.ke.I7.bp.M7",
        "oc.5O.J1.ct.Rh.mS.Xf.aI.hv.ke.I7.bp.M7",
    );
}

#[test]
fn hiberella_auto_gen_test_452() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Ks", "Ks.ik.lI.Hy.2d.3u.86.wM.Oj.AR.7y.Hi.Ho.s5");
}

#[test]
fn hiberella_auto_gen_test_453() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "yl.5w", "yl.5w.EZ.1Z.rd.WX.X3.EJ.9O.Yi.td.DQ.xu.f7");
}

#[test]
fn hiberella_auto_gen_test_454() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "92.50.cw",
        "92.50.cw.aX.Tr.2U.ph.Kc.zK.FQ.Gz.Xv.zn.m0",
    );
}

#[test]
fn hiberella_auto_gen_test_455() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "KH.rs.Wi.nq",
        "KH.rs.Wi.nq.YP.39.ql.y5.tM.bg.fj.zW.Jw.TZ",
    );
}

#[test]
fn hiberella_auto_gen_test_456() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Aq.Lb.as.fr.t0",
        "Aq.Lb.as.fr.t0.MM.1Z.gj.jM.sO.Yi.0b.7A.8k",
    );
}

#[test]
fn hiberella_auto_gen_test_457() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "O7.yf.4W.x9.A6.uv",
        "O7.yf.4W.x9.A6.uv.6s.Bw.JH.o0.hv.8D.4P.2D",
    );
}

#[test]
fn hiberella_auto_gen_test_458() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "S3.9L.MU.4o.X5.b7.FH",
        "S3.9L.MU.4o.X5.b7.FH.Zq.4y.dK.Oz.0N.eE.52",
    );
}

#[test]
fn hiberella_auto_gen_test_459() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "9o.YE.i0.t2.mX.sK.ad.z3",
        "9o.YE.i0.t2.mX.sK.ad.z3.EJ.TP.s4.ws.ep.d3",
    );
}

#[test]
fn hiberella_auto_gen_test_460() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "uw.MV.3t.XR.aR.wF.zt.TJ.O5",
        "uw.MV.3t.XR.aR.wF.zt.TJ.O5.ak.LS.rZ.Na.IQ",
    );
}

#[test]
fn hiberella_auto_gen_test_461() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "wa.w1.zP.8U.Yr.oE.2V.CV.YU.hX",
        "wa.w1.zP.8U.Yr.oE.2V.CV.YU.hX.6W.SH.Fy.15",
    );
}

#[test]
fn hiberella_auto_gen_test_462() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "UN.T0.fB.nZ.26.kJ.Jz.Ej.FX.YR.qG",
        "UN.T0.fB.nZ.26.kJ.Jz.Ej.FX.YR.qG.to.dJ.tz",
    );
}

#[test]
fn hiberella_auto_gen_test_463() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "dj.Dt.lS.bI.zh.U9.Hm.jE.al.eX.Fe.Yh",
        "dj.Dt.lS.bI.zh.U9.Hm.jE.al.eX.Fe.Yh.dL.15",
    );
}

#[test]
fn hiberella_auto_gen_test_464() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "CL.1P.Z0.l6.Jf.WA.vz.q8.Wm.Oe.3f.gx.Nk",
        "CL.1P.Z0.l6.Jf.WA.vz.q8.Wm.Oe.3f.gx.Nk.wY",
    );
}

#[test]
fn hiberella_auto_gen_test_465() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "GC.qY.J1.Dn.8h.cD.KB.dl.cp.kk.aE.QZ.uW.XH",
        "GC.qY.J1.Dn.8h.cD.KB.dl.cp.kk.aE.QZ.uW.XH",
    );
}

#[test]
fn hiberella_auto_gen_test_466() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "NJ", "NJ.ok.El.GR.5P.eX.SX.nz.OF.rF.1Y.ku.iV.0U.uX");
}

#[test]
fn hiberella_auto_gen_test_467() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "CJ.kH",
        "CJ.kH.pO.MP.9R.ro.Su.9D.hO.w7.hc.Tg.HC.3h.0W",
    );
}

#[test]
fn hiberella_auto_gen_test_468() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Qu.7f.6W",
        "Qu.7f.6W.57.z2.IW.0k.gK.LM.RZ.YY.xt.Me.1U.YT",
    );
}

#[test]
fn hiberella_auto_gen_test_469() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "NM.x8.RT.h0",
        "NM.x8.RT.h0.7g.Ku.A1.oF.5I.D0.GA.Rn.MM.LB.08",
    );
}

#[test]
fn hiberella_auto_gen_test_470() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "mP.hA.jF.uY.BC",
        "mP.hA.jF.uY.BC.Lj.Am.nk.Zd.44.aI.Pc.ia.sl.hJ",
    );
}

#[test]
fn hiberella_auto_gen_test_471() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "wr.0n.7N.KV.AJ.Ft",
        "wr.0n.7N.KV.AJ.Ft.N9.CX.Ar.Et.dN.k2.32.z1.JS",
    );
}

#[test]
fn hiberella_auto_gen_test_472() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Ys.wo.La.w9.vA.f6.oO",
        "Ys.wo.La.w9.vA.f6.oO.X2.9f.1B.lq.oC.EY.zJ.EK",
    );
}

#[test]
fn hiberella_auto_gen_test_473() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "dC.a4.Wp.wR.uJ.JX.dQ.fG",
        "dC.a4.Wp.wR.uJ.JX.dQ.fG.Iu.gz.dE.bp.Qt.YB.3u",
    );
}

#[test]
fn hiberella_auto_gen_test_474() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Rb.gS.rh.5s.VT.HD.Q6.s9.jk",
        "Rb.gS.rh.5s.VT.HD.Q6.s9.jk.SG.k7.fG.CY.BV.M6",
    );
}

#[test]
fn hiberella_auto_gen_test_475() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "cM.d1.kW.xb.lW.t9.nr.RY.Kd.qR",
        "cM.d1.kW.xb.lW.t9.nr.RY.Kd.qR.wJ.Sk.ba.6E.7e",
    );
}

#[test]
fn hiberella_auto_gen_test_476() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "i1.5O.FR.ed.nY.yp.ha.9J.fS.0q.mL",
        "i1.5O.FR.ed.nY.yp.ha.9J.fS.0q.mL.q6.9x.rZ.Je",
    );
}

#[test]
fn hiberella_auto_gen_test_477() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "F8.uO.HX.0m.7l.Cn.9P.ec.eB.t7.aw.qs",
        "F8.uO.HX.0m.7l.Cn.9P.ec.eB.t7.aw.qs.Pq.RV.CE",
    );
}

#[test]
fn hiberella_auto_gen_test_478() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "83.yh.E9.OQ.Un.hV.j8.2S.Jy.Zi.oA.Xi.51",
        "83.yh.E9.OQ.Un.hV.j8.2S.Jy.Zi.oA.Xi.51.AC.wp",
    );
}

#[test]
fn hiberella_auto_gen_test_479() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Eq.Go.iz.xF.fi.ej.vQ.5S.L4.m8.Kt.UX.H4.yd",
        "Eq.Go.iz.xF.fi.ej.vQ.5S.L4.m8.Kt.UX.H4.yd.fA",
    );
}

#[test]
fn hiberella_auto_gen_test_480() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Te.0I.4a.as.J8.AG.Dr.eW.OI.yM.TV.wD.Ig.JZ.1S",
        "Te.0I.4a.as.J8.AG.Dr.eW.OI.yM.TV.wD.Ig.JZ.1S",
    );
}

#[test]
fn hiberella_auto_gen_test_481() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "eu", "eu.TA", vec![String::from("TA")]);
}

#[test]
fn hiberella_auto_gen_test_482() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "kN",
        "kN.fc.Rj",
        vec![String::from("fc"), String::from("Rj")],
    );
}

#[test]
fn hiberella_auto_gen_test_483() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "ch.vK", "ch.vK.C6", vec![String::from("C6")]);
}

#[test]
fn hiberella_auto_gen_test_484() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "5B",
        "5B.nK.9e.K3",
        vec![String::from("nK"), String::from("9e"), String::from("K3")],
    );
}

#[test]
fn hiberella_auto_gen_test_485() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "RS.0j",
        "RS.0j.mI.AT",
        vec![String::from("mI"), String::from("AT")],
    );
}

#[test]
fn hiberella_auto_gen_test_486() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "TE.KJ.te", "TE.KJ.te.qm", vec![String::from("qm")]);
}

#[test]
fn hiberella_auto_gen_test_487() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "5K",
        "5K.m7.eH.Sm.07",
        vec![
            String::from("m7"),
            String::from("eH"),
            String::from("Sm"),
            String::from("07"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_488() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Cf.G5",
        "Cf.G5.AS.tG.1q",
        vec![String::from("AS"), String::from("tG"), String::from("1q")],
    );
}

#[test]
fn hiberella_auto_gen_test_489() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "uL.oI.Sh",
        "uL.oI.Sh.iN.7o",
        vec![String::from("iN"), String::from("7o")],
    );
}

#[test]
fn hiberella_auto_gen_test_490() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Hh.Dp.d0.z1",
        "Hh.Dp.d0.z1.ZS",
        vec![String::from("ZS")],
    );
}

#[test]
fn hiberella_auto_gen_test_491() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "lG",
        "lG.1Q.Ew.hP.BK.Rv",
        vec![
            String::from("1Q"),
            String::from("Ew"),
            String::from("hP"),
            String::from("BK"),
            String::from("Rv"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_492() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Fj.FS",
        "Fj.FS.jC.ix.gm.7E",
        vec![
            String::from("jC"),
            String::from("ix"),
            String::from("gm"),
            String::from("7E"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_493() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "bE.M3.8a",
        "bE.M3.8a.bP.qy.Xo",
        vec![String::from("bP"), String::from("qy"), String::from("Xo")],
    );
}

#[test]
fn hiberella_auto_gen_test_494() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "20.20.y9.OR",
        "20.20.y9.OR.Lw.2Q",
        vec![String::from("Lw"), String::from("2Q")],
    );
}

#[test]
fn hiberella_auto_gen_test_495() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "EK.uA.sn.6d.4L",
        "EK.uA.sn.6d.4L.Iz",
        vec![String::from("Iz")],
    );
}

#[test]
fn hiberella_auto_gen_test_496() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "ae",
        "ae.He.Jd.97.6W.UW.7O",
        vec![
            String::from("He"),
            String::from("Jd"),
            String::from("97"),
            String::from("6W"),
            String::from("UW"),
            String::from("7O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_497() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "by.cC",
        "by.cC.xO.8A.Fb.K3.yX",
        vec![
            String::from("xO"),
            String::from("8A"),
            String::from("Fb"),
            String::from("K3"),
            String::from("yX"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_498() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "MK.ZW.ZR",
        "MK.ZW.ZR.gW.1Y.Bz.rZ",
        vec![
            String::from("gW"),
            String::from("1Y"),
            String::from("Bz"),
            String::from("rZ"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_499() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "tc.Ls.Wk.Ke",
        "tc.Ls.Wk.Ke.ZU.4z.e3",
        vec![String::from("ZU"), String::from("4z"), String::from("e3")],
    );
}

#[test]
fn hiberella_auto_gen_test_500() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "jZ.qr.vp.ft.Qt",
        "jZ.qr.vp.ft.Qt.F0.8y",
        vec![String::from("F0"), String::from("8y")],
    );
}

#[test]
fn hiberella_auto_gen_test_501() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "20.GU.o7.Kp.Bm.AH",
        "20.GU.o7.Kp.Bm.AH.Vh",
        vec![String::from("Vh")],
    );
}

#[test]
fn hiberella_auto_gen_test_502() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A0",
        "A0.fR.je.mh.um.Sr.wJ.ZG",
        vec![
            String::from("fR"),
            String::from("je"),
            String::from("mh"),
            String::from("um"),
            String::from("Sr"),
            String::from("wJ"),
            String::from("ZG"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_503() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "gb.FX",
        "gb.FX.fP.tg.km.VR.sZ.KQ",
        vec![
            String::from("fP"),
            String::from("tg"),
            String::from("km"),
            String::from("VR"),
            String::from("sZ"),
            String::from("KQ"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_504() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "0H.U5.Tg",
        "0H.U5.Tg.l9.lR.g2.Gj.Ha",
        vec![
            String::from("l9"),
            String::from("lR"),
            String::from("g2"),
            String::from("Gj"),
            String::from("Ha"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_505() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Ml.Ts.8E.5l",
        "Ml.Ts.8E.5l.bs.1I.PJ.Jy",
        vec![
            String::from("bs"),
            String::from("1I"),
            String::from("PJ"),
            String::from("Jy"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_506() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "s6.li.4R.mG.DM",
        "s6.li.4R.mG.DM.WC.pN.LC",
        vec![String::from("WC"), String::from("pN"), String::from("LC")],
    );
}

#[test]
fn hiberella_auto_gen_test_507() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Fp.DM.F4.8f.pT.fJ",
        "Fp.DM.F4.8f.pT.fJ.hD.gK",
        vec![String::from("hD"), String::from("gK")],
    );
}

#[test]
fn hiberella_auto_gen_test_508() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "2m.6y.gb.0a.Op.zi.N1",
        "2m.6y.gb.0a.Op.zi.N1.H0",
        vec![String::from("H0")],
    );
}

#[test]
fn hiberella_auto_gen_test_509() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "d4",
        "d4.wq.Wm.pe.pM.4j.HM.OV.hL",
        vec![
            String::from("wq"),
            String::from("Wm"),
            String::from("pe"),
            String::from("pM"),
            String::from("4j"),
            String::from("HM"),
            String::from("OV"),
            String::from("hL"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_510() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "h3.g4",
        "h3.g4.ec.Mo.7t.c3.lf.Ql.jD",
        vec![
            String::from("ec"),
            String::from("Mo"),
            String::from("7t"),
            String::from("c3"),
            String::from("lf"),
            String::from("Ql"),
            String::from("jD"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_511() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "oL.fu.Xc",
        "oL.fu.Xc.kA.kg.QE.ZI.aX.RZ",
        vec![
            String::from("kA"),
            String::from("kg"),
            String::from("QE"),
            String::from("ZI"),
            String::from("aX"),
            String::from("RZ"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_512() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Aw.KI.WQ.Ld",
        "Aw.KI.WQ.Ld.JW.us.Ma.dc.XQ",
        vec![
            String::from("JW"),
            String::from("us"),
            String::from("Ma"),
            String::from("dc"),
            String::from("XQ"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_513() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "pc.EL.1x.eq.Ld",
        "pc.EL.1x.eq.Ld.2B.89.1u.yn",
        vec![
            String::from("2B"),
            String::from("89"),
            String::from("1u"),
            String::from("yn"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_514() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Zw.Nt.Fn.sH.CP.fT",
        "Zw.Nt.Fn.sH.CP.fT.DE.cY.vt",
        vec![String::from("DE"), String::from("cY"), String::from("vt")],
    );
}

#[test]
fn hiberella_auto_gen_test_515() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Jo.qq.6f.S6.y5.q5.oM",
        "Jo.qq.6f.S6.y5.q5.oM.dm.kO",
        vec![String::from("dm"), String::from("kO")],
    );
}

#[test]
fn hiberella_auto_gen_test_516() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Tr.Uf.o3.La.vE.EE.R1.7P",
        "Tr.Uf.o3.La.vE.EE.R1.7P.cI",
        vec![String::from("cI")],
    );
}

#[test]
fn hiberella_auto_gen_test_517() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "by",
        "by.NY.2z.5l.hg.pY.T7.mI.4w.pc",
        vec![
            String::from("NY"),
            String::from("2z"),
            String::from("5l"),
            String::from("hg"),
            String::from("pY"),
            String::from("T7"),
            String::from("mI"),
            String::from("4w"),
            String::from("pc"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_518() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "kX.o5",
        "kX.o5.ht.sk.o2.mh.62.Fh.Ys.Sv",
        vec![
            String::from("ht"),
            String::from("sk"),
            String::from("o2"),
            String::from("mh"),
            String::from("62"),
            String::from("Fh"),
            String::from("Ys"),
            String::from("Sv"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_519() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "2D.xE.2J",
        "2D.xE.2J.4f.I4.Kg.8j.Ja.zd.js",
        vec![
            String::from("4f"),
            String::from("I4"),
            String::from("Kg"),
            String::from("8j"),
            String::from("Ja"),
            String::from("zd"),
            String::from("js"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_520() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "WM.gl.VQ.pc",
        "WM.gl.VQ.pc.BM.yj.79.eK.2d.MB",
        vec![
            String::from("BM"),
            String::from("yj"),
            String::from("79"),
            String::from("eK"),
            String::from("2d"),
            String::from("MB"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_521() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "sV.d6.ls.O4.6K",
        "sV.d6.ls.O4.6K.9z.dI.Tc.FO.N7",
        vec![
            String::from("9z"),
            String::from("dI"),
            String::from("Tc"),
            String::from("FO"),
            String::from("N7"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_522() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "2x.hG.ci.ed.qe.jA",
        "2x.hG.ci.ed.qe.jA.Bk.Qw.Yr.sK",
        vec![
            String::from("Bk"),
            String::from("Qw"),
            String::from("Yr"),
            String::from("sK"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_523() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Y8.Bw.Au.Q0.0x.pr.dS",
        "Y8.Bw.Au.Q0.0x.pr.dS.qC.zP.T2",
        vec![String::from("qC"), String::from("zP"), String::from("T2")],
    );
}

#[test]
fn hiberella_auto_gen_test_524() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "LO.mA.pb.Wb.m7.pW.d5.Op",
        "LO.mA.pb.Wb.m7.pW.d5.Op.f1.tW",
        vec![String::from("f1"), String::from("tW")],
    );
}

#[test]
fn hiberella_auto_gen_test_525() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Ze.Uf.XL.ZJ.S4.Ny.Ue.1J.mD",
        "Ze.Uf.XL.ZJ.S4.Ny.Ue.1J.mD.n8",
        vec![String::from("n8")],
    );
}

#[test]
fn hiberella_auto_gen_test_526() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "bM",
        "bM.WO.gj.D2.hm.3B.Cn.A6.S8.69.iw",
        vec![
            String::from("WO"),
            String::from("gj"),
            String::from("D2"),
            String::from("hm"),
            String::from("3B"),
            String::from("Cn"),
            String::from("A6"),
            String::from("S8"),
            String::from("69"),
            String::from("iw"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_527() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "WK.6m",
        "WK.6m.Fv.fU.lV.8D.h9.BW.UF.Og.IV",
        vec![
            String::from("Fv"),
            String::from("fU"),
            String::from("lV"),
            String::from("8D"),
            String::from("h9"),
            String::from("BW"),
            String::from("UF"),
            String::from("Og"),
            String::from("IV"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_528() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "VV.On.wO",
        "VV.On.wO.g5.OM.zq.u3.Wg.fx.eo.Nh",
        vec![
            String::from("g5"),
            String::from("OM"),
            String::from("zq"),
            String::from("u3"),
            String::from("Wg"),
            String::from("fx"),
            String::from("eo"),
            String::from("Nh"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_529() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "vZ.VJ.Wp.pc",
        "vZ.VJ.Wp.pc.IM.DT.19.xe.Ec.6U.Kt",
        vec![
            String::from("IM"),
            String::from("DT"),
            String::from("19"),
            String::from("xe"),
            String::from("Ec"),
            String::from("6U"),
            String::from("Kt"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_530() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "2r.9V.Rm.21.Tj",
        "2r.9V.Rm.21.Tj.vi.p6.fe.ul.l4.Bp",
        vec![
            String::from("vi"),
            String::from("p6"),
            String::from("fe"),
            String::from("ul"),
            String::from("l4"),
            String::from("Bp"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_531() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "37.gO.s1.XE.sq.Fa",
        "37.gO.s1.XE.sq.Fa.d9.tn.XT.Gd.Hr",
        vec![
            String::from("d9"),
            String::from("tn"),
            String::from("XT"),
            String::from("Gd"),
            String::from("Hr"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_532() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Ck.WK.Ft.eb.8L.jb.2T",
        "Ck.WK.Ft.eb.8L.jb.2T.Bz.81.cH.wr",
        vec![
            String::from("Bz"),
            String::from("81"),
            String::from("cH"),
            String::from("wr"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_533() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "05.qa.cZ.SM.2h.wL.xu.Bv",
        "05.qa.cZ.SM.2h.wL.xu.Bv.8l.Lb.6Q",
        vec![String::from("8l"), String::from("Lb"), String::from("6Q")],
    );
}

#[test]
fn hiberella_auto_gen_test_534() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "RJ.sN.c8.RD.b8.yp.eV.EJ.qF",
        "RJ.sN.c8.RD.b8.yp.eV.EJ.qF.sS.ju",
        vec![String::from("sS"), String::from("ju")],
    );
}

#[test]
fn hiberella_auto_gen_test_535() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Z1.Ig.h7.Pk.a6.12.2G.K1.FO.bA",
        "Z1.Ig.h7.Pk.a6.12.2G.K1.FO.bA.kv",
        vec![String::from("kv")],
    );
}

#[test]
fn hiberella_auto_gen_test_536() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "sr",
        "sr.7b.hy.RS.N7.QV.QT.eU.YC.Ia.I1.Sn",
        vec![
            String::from("7b"),
            String::from("hy"),
            String::from("RS"),
            String::from("N7"),
            String::from("QV"),
            String::from("QT"),
            String::from("eU"),
            String::from("YC"),
            String::from("Ia"),
            String::from("I1"),
            String::from("Sn"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_537() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "tU.8I",
        "tU.8I.gi.0b.zG.n4.eG.gl.u4.r8.Iq.by",
        vec![
            String::from("gi"),
            String::from("0b"),
            String::from("zG"),
            String::from("n4"),
            String::from("eG"),
            String::from("gl"),
            String::from("u4"),
            String::from("r8"),
            String::from("Iq"),
            String::from("by"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_538() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "1h.f6.Oi",
        "1h.f6.Oi.6K.Xv.zo.Tu.Kp.g2.Mh.VP.QD",
        vec![
            String::from("6K"),
            String::from("Xv"),
            String::from("zo"),
            String::from("Tu"),
            String::from("Kp"),
            String::from("g2"),
            String::from("Mh"),
            String::from("VP"),
            String::from("QD"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_539() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "yU.pZ.nA.cH",
        "yU.pZ.nA.cH.4O.L2.gh.x5.VJ.e9.un.Qb",
        vec![
            String::from("4O"),
            String::from("L2"),
            String::from("gh"),
            String::from("x5"),
            String::from("VJ"),
            String::from("e9"),
            String::from("un"),
            String::from("Qb"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_540() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "wg.wj.BB.ei.7F",
        "wg.wj.BB.ei.7F.JY.gV.zy.Gn.AE.Tw.DK",
        vec![
            String::from("JY"),
            String::from("gV"),
            String::from("zy"),
            String::from("Gn"),
            String::from("AE"),
            String::from("Tw"),
            String::from("DK"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_541() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "HW.EJ.14.j8.WQ.xF",
        "HW.EJ.14.j8.WQ.xF.jm.9t.1c.pO.2R.Mr",
        vec![
            String::from("jm"),
            String::from("9t"),
            String::from("1c"),
            String::from("pO"),
            String::from("2R"),
            String::from("Mr"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_542() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "HH.Q9.IS.Kg.UK.yU.D4",
        "HH.Q9.IS.Kg.UK.yU.D4.Xi.hl.WH.ac.tW",
        vec![
            String::from("Xi"),
            String::from("hl"),
            String::from("WH"),
            String::from("ac"),
            String::from("tW"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_543() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "VO.oc.hW.A1.ih.jk.JD.fz",
        "VO.oc.hW.A1.ih.jk.JD.fz.5e.75.au.UY",
        vec![
            String::from("5e"),
            String::from("75"),
            String::from("au"),
            String::from("UY"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_544() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "jP.gn.qv.eB.VY.F0.5v.Oc.1j",
        "jP.gn.qv.eB.VY.F0.5v.Oc.1j.sX.b1.Vc",
        vec![String::from("sX"), String::from("b1"), String::from("Vc")],
    );
}

#[test]
fn hiberella_auto_gen_test_545() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Di.Wq.vQ.IW.6l.zo.GN.Kj.2v.lz",
        "Di.Wq.vQ.IW.6l.zo.GN.Kj.2v.lz.V2.XC",
        vec![String::from("V2"), String::from("XC")],
    );
}

#[test]
fn hiberella_auto_gen_test_546() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "8U.jO.OQ.TS.oa.qf.Vl.QB.ks.Cu.AK",
        "8U.jO.OQ.TS.oa.qf.Vl.QB.ks.Cu.AK.4M",
        vec![String::from("4M")],
    );
}

#[test]
fn hiberella_auto_gen_test_547() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "m5",
        "m5.Og.Sl.CY.fL.Ht.jV.ux.oF.eI.Je.PZ.rG",
        vec![
            String::from("Og"),
            String::from("Sl"),
            String::from("CY"),
            String::from("fL"),
            String::from("Ht"),
            String::from("jV"),
            String::from("ux"),
            String::from("oF"),
            String::from("eI"),
            String::from("Je"),
            String::from("PZ"),
            String::from("rG"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_548() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "7E.6H",
        "7E.6H.jT.ST.k0.lO.fl.Bq.cA.6D.6M.Ar.hi",
        vec![
            String::from("jT"),
            String::from("ST"),
            String::from("k0"),
            String::from("lO"),
            String::from("fl"),
            String::from("Bq"),
            String::from("cA"),
            String::from("6D"),
            String::from("6M"),
            String::from("Ar"),
            String::from("hi"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_549() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Sn.Rl.jD",
        "Sn.Rl.jD.qx.So.0q.z6.mz.GZ.T9.Qt.ww.yr",
        vec![
            String::from("qx"),
            String::from("So"),
            String::from("0q"),
            String::from("z6"),
            String::from("mz"),
            String::from("GZ"),
            String::from("T9"),
            String::from("Qt"),
            String::from("ww"),
            String::from("yr"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_550() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "9n.W8.DM.g8",
        "9n.W8.DM.g8.h3.4x.QS.h2.ok.Zd.ot.S8.Ib",
        vec![
            String::from("h3"),
            String::from("4x"),
            String::from("QS"),
            String::from("h2"),
            String::from("ok"),
            String::from("Zd"),
            String::from("ot"),
            String::from("S8"),
            String::from("Ib"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_551() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "o0.8s.9R.gH.53",
        "o0.8s.9R.gH.53.UO.cm.m4.Gl.3j.pA.4q.PP",
        vec![
            String::from("UO"),
            String::from("cm"),
            String::from("m4"),
            String::from("Gl"),
            String::from("3j"),
            String::from("pA"),
            String::from("4q"),
            String::from("PP"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_552() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Bl.Rf.H1.dL.RM.ap",
        "Bl.Rf.H1.dL.RM.ap.qP.7R.gx.pt.h4.RS.mA",
        vec![
            String::from("qP"),
            String::from("7R"),
            String::from("gx"),
            String::from("pt"),
            String::from("h4"),
            String::from("RS"),
            String::from("mA"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_553() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "W9.aV.FV.TW.ej.K1.U9",
        "W9.aV.FV.TW.ej.K1.U9.2c.4l.M2.fK.ae.wy",
        vec![
            String::from("2c"),
            String::from("4l"),
            String::from("M2"),
            String::from("fK"),
            String::from("ae"),
            String::from("wy"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_554() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "NM.HC.oo.YE.Iw.Zq.RH.bs",
        "NM.HC.oo.YE.Iw.Zq.RH.bs.GT.z8.Pa.yb.60",
        vec![
            String::from("GT"),
            String::from("z8"),
            String::from("Pa"),
            String::from("yb"),
            String::from("60"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_555() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Wq.zj.xG.Qb.Lo.DY.E5.zW.as",
        "Wq.zj.xG.Qb.Lo.DY.E5.zW.as.G6.VJ.5X.RZ",
        vec![
            String::from("G6"),
            String::from("VJ"),
            String::from("5X"),
            String::from("RZ"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_556() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Zx.xk.vy.3C.H4.w4.W9.0B.uh.FF",
        "Zx.xk.vy.3C.H4.w4.W9.0B.uh.FF.99.qC.fb",
        vec![String::from("99"), String::from("qC"), String::from("fb")],
    );
}

#[test]
fn hiberella_auto_gen_test_557() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "62.0u.Nk.A3.tq.zE.sA.r2.XU.Va.uI",
        "62.0u.Nk.A3.tq.zE.sA.r2.XU.Va.uI.Nf.Zh",
        vec![String::from("Nf"), String::from("Zh")],
    );
}

#[test]
fn hiberella_auto_gen_test_558() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "TT.kH.H2.jg.0U.vF.Ki.aE.ld.JU.Nn.SQ",
        "TT.kH.H2.jg.0U.vF.Ki.aE.ld.JU.Nn.SQ.Gh",
        vec![String::from("Gh")],
    );
}

#[test]
fn hiberella_auto_gen_test_559() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "3u",
        "3u.z4.lB.BV.CU.tI.EX.oC.wk.LY.ab.Je.Cs.Ry",
        vec![
            String::from("z4"),
            String::from("lB"),
            String::from("BV"),
            String::from("CU"),
            String::from("tI"),
            String::from("EX"),
            String::from("oC"),
            String::from("wk"),
            String::from("LY"),
            String::from("ab"),
            String::from("Je"),
            String::from("Cs"),
            String::from("Ry"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_560() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "XI.KS",
        "XI.KS.Bx.TK.Fn.Co.7j.o2.MG.F0.TR.tr.AG.1E",
        vec![
            String::from("Bx"),
            String::from("TK"),
            String::from("Fn"),
            String::from("Co"),
            String::from("7j"),
            String::from("o2"),
            String::from("MG"),
            String::from("F0"),
            String::from("TR"),
            String::from("tr"),
            String::from("AG"),
            String::from("1E"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_561() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "87.Sj.FX",
        "87.Sj.FX.no.on.Ii.HC.Hz.3U.ax.Tf.RR.E1.C3",
        vec![
            String::from("no"),
            String::from("on"),
            String::from("Ii"),
            String::from("HC"),
            String::from("Hz"),
            String::from("3U"),
            String::from("ax"),
            String::from("Tf"),
            String::from("RR"),
            String::from("E1"),
            String::from("C3"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_562() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "u5.GO.CA.Lu",
        "u5.GO.CA.Lu.zB.S8.Ch.lk.34.7d.hJ.UP.9f.sB",
        vec![
            String::from("zB"),
            String::from("S8"),
            String::from("Ch"),
            String::from("lk"),
            String::from("34"),
            String::from("7d"),
            String::from("hJ"),
            String::from("UP"),
            String::from("9f"),
            String::from("sB"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_563() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "me.oI.CE.7J.Ux",
        "me.oI.CE.7J.Ux.2v.It.r1.Um.Dn.Nh.eu.RU.0b",
        vec![
            String::from("2v"),
            String::from("It"),
            String::from("r1"),
            String::from("Um"),
            String::from("Dn"),
            String::from("Nh"),
            String::from("eu"),
            String::from("RU"),
            String::from("0b"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_564() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "fW.o2.Vp.oN.e9.X4",
        "fW.o2.Vp.oN.e9.X4.4s.Lf.0h.yj.NG.NY.Hk.gi",
        vec![
            String::from("4s"),
            String::from("Lf"),
            String::from("0h"),
            String::from("yj"),
            String::from("NG"),
            String::from("NY"),
            String::from("Hk"),
            String::from("gi"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_565() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "68.yd.GM.wJ.K8.FT.HJ",
        "68.yd.GM.wJ.K8.FT.HJ.xY.qU.25.k7.58.4M.dD",
        vec![
            String::from("xY"),
            String::from("qU"),
            String::from("25"),
            String::from("k7"),
            String::from("58"),
            String::from("4M"),
            String::from("dD"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_566() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "8g.7o.JC.xZ.JM.7P.Ew.5Y",
        "8g.7o.JC.xZ.JM.7P.Ew.5Y.Qt.Nw.WS.6r.4Y.kn",
        vec![
            String::from("Qt"),
            String::from("Nw"),
            String::from("WS"),
            String::from("6r"),
            String::from("4Y"),
            String::from("kn"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_567() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Sd.nJ.T0.Jh.gS.Y1.a4.Q5.Ce",
        "Sd.nJ.T0.Jh.gS.Y1.a4.Q5.Ce.SD.aB.1Z.AL.Q2",
        vec![
            String::from("SD"),
            String::from("aB"),
            String::from("1Z"),
            String::from("AL"),
            String::from("Q2"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_568() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Ga.Sj.6S.EZ.AC.gj.hX.dz.RE.sU",
        "Ga.Sj.6S.EZ.AC.gj.hX.dz.RE.sU.v9.Ph.ef.ae",
        vec![
            String::from("v9"),
            String::from("Ph"),
            String::from("ef"),
            String::from("ae"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_569() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "g6.tr.dR.k1.KY.pK.Cj.xk.ig.QE.sl",
        "g6.tr.dR.k1.KY.pK.Cj.xk.ig.QE.sl.DZ.6Q.WN",
        vec![String::from("DZ"), String::from("6Q"), String::from("WN")],
    );
}

#[test]
fn hiberella_auto_gen_test_570() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "BH.xH.vu.Nv.AX.8w.IC.Ou.NB.Zc.VN.cL",
        "BH.xH.vu.Nv.AX.8w.IC.Ou.NB.Zc.VN.cL.pX.Zt",
        vec![String::from("pX"), String::from("Zt")],
    );
}

#[test]
fn hiberella_auto_gen_test_571() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "wr.ri.AG.JF.1t.EG.KW.tF.em.nQ.HE.uB.zg",
        "wr.ri.AG.JF.1t.EG.KW.tF.em.nQ.HE.uB.zg.RL",
        vec![String::from("RL")],
    );
}

#[test]
fn hiberella_auto_gen_test_572() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "l8",
        "l8.h4.Lz.df.gL.1j.A1.iE.9L.w1.h6.UW.Oq.Eu.vS",
        vec![
            String::from("h4"),
            String::from("Lz"),
            String::from("df"),
            String::from("gL"),
            String::from("1j"),
            String::from("A1"),
            String::from("iE"),
            String::from("9L"),
            String::from("w1"),
            String::from("h6"),
            String::from("UW"),
            String::from("Oq"),
            String::from("Eu"),
            String::from("vS"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_573() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "7x.x8",
        "7x.x8.K3.og.BN.fY.qg.Xd.24.7T.V9.Fl.26.y1.9d",
        vec![
            String::from("K3"),
            String::from("og"),
            String::from("BN"),
            String::from("fY"),
            String::from("qg"),
            String::from("Xd"),
            String::from("24"),
            String::from("7T"),
            String::from("V9"),
            String::from("Fl"),
            String::from("26"),
            String::from("y1"),
            String::from("9d"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_574() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Wm.5T.JZ",
        "Wm.5T.JZ.8L.BI.JE.Lb.cV.oW.O9.tZ.kW.Kv.Pz.Ih",
        vec![
            String::from("8L"),
            String::from("BI"),
            String::from("JE"),
            String::from("Lb"),
            String::from("cV"),
            String::from("oW"),
            String::from("O9"),
            String::from("tZ"),
            String::from("kW"),
            String::from("Kv"),
            String::from("Pz"),
            String::from("Ih"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_575() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "HA.M5.gI.Ip",
        "HA.M5.gI.Ip.Ai.RG.aC.Fm.6X.gZ.dP.sM.Xq.3h.Jn",
        vec![
            String::from("Ai"),
            String::from("RG"),
            String::from("aC"),
            String::from("Fm"),
            String::from("6X"),
            String::from("gZ"),
            String::from("dP"),
            String::from("sM"),
            String::from("Xq"),
            String::from("3h"),
            String::from("Jn"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_576() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "SP.QW.pl.ke.XY",
        "SP.QW.pl.ke.XY.wm.TH.ac.Iz.ae.yX.0f.i7.jL.fj",
        vec![
            String::from("wm"),
            String::from("TH"),
            String::from("ac"),
            String::from("Iz"),
            String::from("ae"),
            String::from("yX"),
            String::from("0f"),
            String::from("i7"),
            String::from("jL"),
            String::from("fj"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_577() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "9N.OT.pn.GX.Hr.Pd",
        "9N.OT.pn.GX.Hr.Pd.vE.6o.HO.eS.N6.04.wF.ls.TP",
        vec![
            String::from("vE"),
            String::from("6o"),
            String::from("HO"),
            String::from("eS"),
            String::from("N6"),
            String::from("04"),
            String::from("wF"),
            String::from("ls"),
            String::from("TP"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_578() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "QO.6j.mv.sY.EZ.tG.oN",
        "QO.6j.mv.sY.EZ.tG.oN.UD.PT.ER.Cz.sH.7q.A5.xa",
        vec![
            String::from("UD"),
            String::from("PT"),
            String::from("ER"),
            String::from("Cz"),
            String::from("sH"),
            String::from("7q"),
            String::from("A5"),
            String::from("xa"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_579() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "0y.JD.f5.B8.5V.cF.7M.QD",
        "0y.JD.f5.B8.5V.cF.7M.QD.KO.Qg.Xt.Lp.46.og.m8",
        vec![
            String::from("KO"),
            String::from("Qg"),
            String::from("Xt"),
            String::from("Lp"),
            String::from("46"),
            String::from("og"),
            String::from("m8"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_580() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "q4.m8.qV.Bh.L0.ZP.Mu.BA.5q",
        "q4.m8.qV.Bh.L0.ZP.Mu.BA.5q.3w.q2.2f.ZB.qC.w9",
        vec![
            String::from("3w"),
            String::from("q2"),
            String::from("2f"),
            String::from("ZB"),
            String::from("qC"),
            String::from("w9"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_581() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "5M.Bl.q1.vX.4C.58.7C.ta.xn.3Z",
        "5M.Bl.q1.vX.4C.58.7C.ta.xn.3Z.KM.J5.Re.d3.7K",
        vec![
            String::from("KM"),
            String::from("J5"),
            String::from("Re"),
            String::from("d3"),
            String::from("7K"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_582() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "tM.UF.Xe.Vw.4k.c7.mC.Cj.Lf.In.al",
        "tM.UF.Xe.Vw.4k.c7.mC.Cj.Lf.In.al.QJ.rs.gz.0W",
        vec![
            String::from("QJ"),
            String::from("rs"),
            String::from("gz"),
            String::from("0W"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_583() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "kR.vF.Xb.As.92.Ly.V1.Hq.2j.T9.QP.aE",
        "kR.vF.Xb.As.92.Ly.V1.Hq.2j.T9.QP.aE.aQ.NO.pd",
        vec![String::from("aQ"), String::from("NO"), String::from("pd")],
    );
}

#[test]
fn hiberella_auto_gen_test_584() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "HL.gg.u6.KJ.rs.IB.AH.02.JD.MS.Cd.yF.pm",
        "HL.gg.u6.KJ.rs.IB.AH.02.JD.MS.Cd.yF.pm.GV.bL",
        vec![String::from("GV"), String::from("bL")],
    );
}

#[test]
fn hiberella_auto_gen_test_585() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "5C.Pc.Bj.Pk.ZN.jx.81.tP.79.Kg.Vm.S6.Jg.Rk",
        "5C.Pc.Bj.Pk.ZN.jx.81.tP.79.Kg.Vm.S6.Jg.Rk.Cy",
        vec![String::from("Cy")],
    );
}

#[test]
fn hiberella_auto_gen_test_586() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "Xr", "Xr.eX", vec![String::from("eX")]);
}

#[test]
fn hiberella_auto_gen_test_587() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "yd",
        "yd.lw.n8",
        vec![String::from("lw"), String::from("n8")],
    );
}

#[test]
fn hiberella_auto_gen_test_588() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "uE.87", "uE.87.qm", vec![String::from("qm")]);
}

#[test]
fn hiberella_auto_gen_test_589() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "3N",
        "3N.8k.vc.Nf",
        vec![String::from("8k"), String::from("vc"), String::from("Nf")],
    );
}

#[test]
fn hiberella_auto_gen_test_590() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Y9.GH",
        "Y9.GH.eC.gO",
        vec![String::from("eC"), String::from("gO")],
    );
}

#[test]
fn hiberella_auto_gen_test_591() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "zt.SR.k4", "zt.SR.k4.yS", vec![String::from("yS")]);
}

#[test]
fn hiberella_auto_gen_test_592() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "1g",
        "1g.0Y.1N.Vo.3T",
        vec![
            String::from("0Y"),
            String::from("1N"),
            String::from("Vo"),
            String::from("3T"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_593() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "1G.xE",
        "1G.xE.dj.hg.WC",
        vec![String::from("dj"), String::from("hg"), String::from("WC")],
    );
}

#[test]
fn hiberella_auto_gen_test_594() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "RB.6u.Fa",
        "RB.6u.Fa.FV.5d",
        vec![String::from("FV"), String::from("5d")],
    );
}

#[test]
fn hiberella_auto_gen_test_595() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Mj.Li.am.GJ",
        "Mj.Li.am.GJ.kb",
        vec![String::from("kb")],
    );
}

#[test]
fn hiberella_auto_gen_test_596() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "fL",
        "fL.3J.Ml.qI.lT.OC",
        vec![
            String::from("3J"),
            String::from("Ml"),
            String::from("qI"),
            String::from("lT"),
            String::from("OC"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_597() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "pq.1o",
        "pq.1o.OV.uu.6N.W8",
        vec![
            String::from("OV"),
            String::from("uu"),
            String::from("6N"),
            String::from("W8"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_598() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "IU.qi.lm",
        "IU.qi.lm.Dh.FH.1N",
        vec![String::from("Dh"), String::from("FH"), String::from("1N")],
    );
}

#[test]
fn hiberella_auto_gen_test_599() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "0q.Gi.Zx.w3",
        "0q.Gi.Zx.w3.oh.Cy",
        vec![String::from("oh"), String::from("Cy")],
    );
}

#[test]
fn hiberella_auto_gen_test_600() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Vc.Oo.Nv.H5.X3",
        "Vc.Oo.Nv.H5.X3.Di",
        vec![String::from("Di")],
    );
}

#[test]
fn hiberella_auto_gen_test_601() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "TN",
        "TN.5o.DA.g7.Da.44.oE",
        vec![
            String::from("5o"),
            String::from("DA"),
            String::from("g7"),
            String::from("Da"),
            String::from("44"),
            String::from("oE"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_602() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "mE.4p",
        "mE.4p.I0.GT.kV.Ul.MR",
        vec![
            String::from("I0"),
            String::from("GT"),
            String::from("kV"),
            String::from("Ul"),
            String::from("MR"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_603() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "bz.xN.CN",
        "bz.xN.CN.Bn.mq.DZ.fI",
        vec![
            String::from("Bn"),
            String::from("mq"),
            String::from("DZ"),
            String::from("fI"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_604() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "0e.Mg.pR.eO",
        "0e.Mg.pR.eO.w4.zu.UI",
        vec![String::from("w4"), String::from("zu"), String::from("UI")],
    );
}

#[test]
fn hiberella_auto_gen_test_605() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "b5.fe.pj.Ia.Sq",
        "b5.fe.pj.Ia.Sq.u8.9n",
        vec![String::from("u8"), String::from("9n")],
    );
}

#[test]
fn hiberella_auto_gen_test_606() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "iC.Zf.hi.Wt.in.mI",
        "iC.Zf.hi.Wt.in.mI.pS",
        vec![String::from("pS")],
    );
}

#[test]
fn hiberella_auto_gen_test_607() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "TI",
        "TI.yO.62.Hl.im.3b.5H.fY",
        vec![
            String::from("yO"),
            String::from("62"),
            String::from("Hl"),
            String::from("im"),
            String::from("3b"),
            String::from("5H"),
            String::from("fY"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_608() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "AF.VN",
        "AF.VN.T5.70.Cz.vJ.rg.zg",
        vec![
            String::from("T5"),
            String::from("70"),
            String::from("Cz"),
            String::from("vJ"),
            String::from("rg"),
            String::from("zg"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_609() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "vO.Oa.Jm",
        "vO.Oa.Jm.Sn.3e.5I.H2.Le",
        vec![
            String::from("Sn"),
            String::from("3e"),
            String::from("5I"),
            String::from("H2"),
            String::from("Le"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_610() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "fc.9u.5l.fc",
        "fc.9u.5l.fc.k2.6g.mS.MZ",
        vec![
            String::from("k2"),
            String::from("6g"),
            String::from("mS"),
            String::from("MZ"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_611() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "xi.Nc.38.EU.SN",
        "xi.Nc.38.EU.SN.i4.gj.Vp",
        vec![String::from("i4"), String::from("gj"), String::from("Vp")],
    );
}

#[test]
fn hiberella_auto_gen_test_612() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "b8.wz.aJ.6k.ej.jc",
        "b8.wz.aJ.6k.ej.jc.A0.wJ",
        vec![String::from("A0"), String::from("wJ")],
    );
}

#[test]
fn hiberella_auto_gen_test_613() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "4W.qi.SI.qm.oP.HI.gA",
        "4W.qi.SI.qm.oP.HI.gA.0I",
        vec![String::from("0I")],
    );
}

#[test]
fn hiberella_auto_gen_test_614() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "EG",
        "EG.qm.ap.CH.Zv.dk.0w.ZD.yS",
        vec![
            String::from("qm"),
            String::from("ap"),
            String::from("CH"),
            String::from("Zv"),
            String::from("dk"),
            String::from("0w"),
            String::from("ZD"),
            String::from("yS"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_615() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "1F.A3",
        "1F.A3.5S.sD.1N.uK.8n.Co.PW",
        vec![
            String::from("5S"),
            String::from("sD"),
            String::from("1N"),
            String::from("uK"),
            String::from("8n"),
            String::from("Co"),
            String::from("PW"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_616() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "tM.0K.g1",
        "tM.0K.g1.Mk.1k.nO.ls.KX.Hv",
        vec![
            String::from("Mk"),
            String::from("1k"),
            String::from("nO"),
            String::from("ls"),
            String::from("KX"),
            String::from("Hv"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_617() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "63.kt.O3.fc",
        "63.kt.O3.fc.Oa.01.wS.bO.3L",
        vec![
            String::from("Oa"),
            String::from("01"),
            String::from("wS"),
            String::from("bO"),
            String::from("3L"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_618() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "hY.fz.PH.eN.H6",
        "hY.fz.PH.eN.H6.u7.pq.fL.MF",
        vec![
            String::from("u7"),
            String::from("pq"),
            String::from("fL"),
            String::from("MF"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_619() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Eq.wK.qe.E6.0V.T4",
        "Eq.wK.qe.E6.0V.T4.Tm.Rp.Bk",
        vec![String::from("Tm"), String::from("Rp"), String::from("Bk")],
    );
}

#[test]
fn hiberella_auto_gen_test_620() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "JF.QE.zx.A2.KJ.tS.yD",
        "JF.QE.zx.A2.KJ.tS.yD.BT.aT",
        vec![String::from("BT"), String::from("aT")],
    );
}

#[test]
fn hiberella_auto_gen_test_621() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "nV.Qo.Re.5v.iR.2C.0Y.D3",
        "nV.Qo.Re.5v.iR.2C.0Y.D3.VC",
        vec![String::from("VC")],
    );
}

#[test]
fn hiberella_auto_gen_test_622() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Ye",
        "Ye.7N.ar.mi.hA.4Q.Dz.DL.KW.we",
        vec![
            String::from("7N"),
            String::from("ar"),
            String::from("mi"),
            String::from("hA"),
            String::from("4Q"),
            String::from("Dz"),
            String::from("DL"),
            String::from("KW"),
            String::from("we"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_623() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "EE.8a",
        "EE.8a.UG.yG.jh.vd.OM.tT.HU.ea",
        vec![
            String::from("UG"),
            String::from("yG"),
            String::from("jh"),
            String::from("vd"),
            String::from("OM"),
            String::from("tT"),
            String::from("HU"),
            String::from("ea"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_624() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "ji.nQ.DA",
        "ji.nQ.DA.mG.bK.s3.Qp.Ht.9p.NU",
        vec![
            String::from("mG"),
            String::from("bK"),
            String::from("s3"),
            String::from("Qp"),
            String::from("Ht"),
            String::from("9p"),
            String::from("NU"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_625() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "NB.HA.qh.bb",
        "NB.HA.qh.bb.MO.kZ.cN.qH.t8.v9",
        vec![
            String::from("MO"),
            String::from("kZ"),
            String::from("cN"),
            String::from("qH"),
            String::from("t8"),
            String::from("v9"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_626() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "qc.Iz.uu.9i.ET",
        "qc.Iz.uu.9i.ET.s6.JH.b3.b2.oo",
        vec![
            String::from("s6"),
            String::from("JH"),
            String::from("b3"),
            String::from("b2"),
            String::from("oo"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_627() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "WJ.wy.rT.Jm.nw.T0",
        "WJ.wy.rT.Jm.nw.T0.bO.Wi.f6.1x",
        vec![
            String::from("bO"),
            String::from("Wi"),
            String::from("f6"),
            String::from("1x"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_628() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "1g.S8.KJ.yS.3V.Dk.vE",
        "1g.S8.KJ.yS.3V.Dk.vE.iR.7N.8I",
        vec![String::from("iR"), String::from("7N"), String::from("8I")],
    );
}

#[test]
fn hiberella_auto_gen_test_629() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "to.pC.l3.34.eK.zI.a8.pr",
        "to.pC.l3.34.eK.zI.a8.pr.hK.DM",
        vec![String::from("hK"), String::from("DM")],
    );
}

#[test]
fn hiberella_auto_gen_test_630() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "5U.9Y.Ky.LI.N5.PD.Ud.ix.pC",
        "5U.9Y.Ky.LI.N5.PD.Ud.ix.pC.KT",
        vec![String::from("KT")],
    );
}

#[test]
fn hiberella_auto_gen_test_631() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "pl",
        "pl.FE.hS.in.rM.4u.EY.DN.MY.GR.zz",
        vec![
            String::from("FE"),
            String::from("hS"),
            String::from("in"),
            String::from("rM"),
            String::from("4u"),
            String::from("EY"),
            String::from("DN"),
            String::from("MY"),
            String::from("GR"),
            String::from("zz"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_632() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "MD.js",
        "MD.js.B0.b1.uo.EI.Hy.hx.uM.00.L5",
        vec![
            String::from("B0"),
            String::from("b1"),
            String::from("uo"),
            String::from("EI"),
            String::from("Hy"),
            String::from("hx"),
            String::from("uM"),
            String::from("00"),
            String::from("L5"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_633() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "ee.DP.g6",
        "ee.DP.g6.Ud.8v.no.rX.gn.cU.6A.KB",
        vec![
            String::from("Ud"),
            String::from("8v"),
            String::from("no"),
            String::from("rX"),
            String::from("gn"),
            String::from("cU"),
            String::from("6A"),
            String::from("KB"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_634() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "hK.nM.PI.jq",
        "hK.nM.PI.jq.bi.AC.gb.fm.vS.BJ.1V",
        vec![
            String::from("bi"),
            String::from("AC"),
            String::from("gb"),
            String::from("fm"),
            String::from("vS"),
            String::from("BJ"),
            String::from("1V"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_635() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "7u.bo.n4.wQ.2r",
        "7u.bo.n4.wQ.2r.SL.Pv.hY.6a.fw.N6",
        vec![
            String::from("SL"),
            String::from("Pv"),
            String::from("hY"),
            String::from("6a"),
            String::from("fw"),
            String::from("N6"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_636() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "B4.Dw.Nc.dV.da.Y1",
        "B4.Dw.Nc.dV.da.Y1.yi.ZS.zY.7M.8M",
        vec![
            String::from("yi"),
            String::from("ZS"),
            String::from("zY"),
            String::from("7M"),
            String::from("8M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_637() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Xq.6T.Yo.LD.gK.I5.K8",
        "Xq.6T.Yo.LD.gK.I5.K8.Eo.GZ.AE.3C",
        vec![
            String::from("Eo"),
            String::from("GZ"),
            String::from("AE"),
            String::from("3C"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_638() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Xh.sZ.mU.cW.vH.DH.LR.K4",
        "Xh.sZ.mU.cW.vH.DH.LR.K4.nX.G1.Dt",
        vec![String::from("nX"), String::from("G1"), String::from("Dt")],
    );
}

#[test]
fn hiberella_auto_gen_test_639() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "tQ.zc.pa.p2.ua.cA.uw.he.hQ",
        "tQ.zc.pa.p2.ua.cA.uw.he.hQ.Bo.ym",
        vec![String::from("Bo"), String::from("ym")],
    );
}

#[test]
fn hiberella_auto_gen_test_640() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "qk.YL.DT.nC.St.w4.9h.Cm.BY.H6",
        "qk.YL.DT.nC.St.w4.9h.Cm.BY.H6.30",
        vec![String::from("30")],
    );
}

#[test]
fn hiberella_auto_gen_test_641() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "wn",
        "wn.P4.ud.jg.Xj.y1.Hk.CU.DX.Y0.YL.kz",
        vec![
            String::from("P4"),
            String::from("ud"),
            String::from("jg"),
            String::from("Xj"),
            String::from("y1"),
            String::from("Hk"),
            String::from("CU"),
            String::from("DX"),
            String::from("Y0"),
            String::from("YL"),
            String::from("kz"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_642() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "FB.Ln",
        "FB.Ln.W9.Uc.g5.XJ.0M.6H.2o.ge.Yl.Vg",
        vec![
            String::from("W9"),
            String::from("Uc"),
            String::from("g5"),
            String::from("XJ"),
            String::from("0M"),
            String::from("6H"),
            String::from("2o"),
            String::from("ge"),
            String::from("Yl"),
            String::from("Vg"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_643() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "RV.sH.iV",
        "RV.sH.iV.Up.LA.Kl.RF.dj.Zy.I7.VD.5f",
        vec![
            String::from("Up"),
            String::from("LA"),
            String::from("Kl"),
            String::from("RF"),
            String::from("dj"),
            String::from("Zy"),
            String::from("I7"),
            String::from("VD"),
            String::from("5f"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_644() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "LZ.Jd.6A.uM",
        "LZ.Jd.6A.uM.Sf.ra.BP.RM.lI.7U.B3.sF",
        vec![
            String::from("Sf"),
            String::from("ra"),
            String::from("BP"),
            String::from("RM"),
            String::from("lI"),
            String::from("7U"),
            String::from("B3"),
            String::from("sF"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_645() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "z1.46.Cs.kM.uZ",
        "z1.46.Cs.kM.uZ.VB.Y6.8L.Zs.Sv.cK.lY",
        vec![
            String::from("VB"),
            String::from("Y6"),
            String::from("8L"),
            String::from("Zs"),
            String::from("Sv"),
            String::from("cK"),
            String::from("lY"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_646() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "qo.CI.AI.BN.m6.dX",
        "qo.CI.AI.BN.m6.dX.iF.nO.Us.JN.O8.Px",
        vec![
            String::from("iF"),
            String::from("nO"),
            String::from("Us"),
            String::from("JN"),
            String::from("O8"),
            String::from("Px"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_647() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "YF.E7.oh.oG.wR.sO.z7",
        "YF.E7.oh.oG.wR.sO.z7.BQ.N2.lz.OS.9a",
        vec![
            String::from("BQ"),
            String::from("N2"),
            String::from("lz"),
            String::from("OS"),
            String::from("9a"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_648() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "hF.wp.g9.WX.gI.uP.bs.YM",
        "hF.wp.g9.WX.gI.uP.bs.YM.Pz.DE.lE.XH",
        vec![
            String::from("Pz"),
            String::from("DE"),
            String::from("lE"),
            String::from("XH"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_649() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "n2.Hx.7j.SF.aL.u2.qj.7O.AB",
        "n2.Hx.7j.SF.aL.u2.qj.7O.AB.HC.N8.u8",
        vec![String::from("HC"), String::from("N8"), String::from("u8")],
    );
}

#[test]
fn hiberella_auto_gen_test_650() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "hV.jr.4D.N2.Oy.T3.RM.UV.8d.SC",
        "hV.jr.4D.N2.Oy.T3.RM.UV.8d.SC.Gi.uV",
        vec![String::from("Gi"), String::from("uV")],
    );
}

#[test]
fn hiberella_auto_gen_test_651() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "K1.Nh.k2.Pl.9m.zk.1J.3A.RM.9R.Dg",
        "K1.Nh.k2.Pl.9m.zk.1J.3A.RM.9R.Dg.2l",
        vec![String::from("2l")],
    );
}

#[test]
fn hiberella_auto_gen_test_652() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "QN",
        "QN.Pa.pw.jh.o6.OU.I5.9I.ts.qa.RB.B4.6x",
        vec![
            String::from("Pa"),
            String::from("pw"),
            String::from("jh"),
            String::from("o6"),
            String::from("OU"),
            String::from("I5"),
            String::from("9I"),
            String::from("ts"),
            String::from("qa"),
            String::from("RB"),
            String::from("B4"),
            String::from("6x"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_653() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "gF.7f",
        "gF.7f.PA.fc.T2.aT.qH.Fo.xu.Ya.so.aJ.Pl",
        vec![
            String::from("PA"),
            String::from("fc"),
            String::from("T2"),
            String::from("aT"),
            String::from("qH"),
            String::from("Fo"),
            String::from("xu"),
            String::from("Ya"),
            String::from("so"),
            String::from("aJ"),
            String::from("Pl"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_654() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "25.iZ.So",
        "25.iZ.So.uY.x1.1g.H8.or.yQ.ui.CI.JF.SL",
        vec![
            String::from("uY"),
            String::from("x1"),
            String::from("1g"),
            String::from("H8"),
            String::from("or"),
            String::from("yQ"),
            String::from("ui"),
            String::from("CI"),
            String::from("JF"),
            String::from("SL"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_655() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Es.go.t7.y6",
        "Es.go.t7.y6.cy.Ev.WW.0x.Td.dx.7Z.Rr.68",
        vec![
            String::from("cy"),
            String::from("Ev"),
            String::from("WW"),
            String::from("0x"),
            String::from("Td"),
            String::from("dx"),
            String::from("7Z"),
            String::from("Rr"),
            String::from("68"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_656() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "qi.Zy.Qx.rm.b1",
        "qi.Zy.Qx.rm.b1.pG.sl.cY.6d.k4.2d.n3.TK",
        vec![
            String::from("pG"),
            String::from("sl"),
            String::from("cY"),
            String::from("6d"),
            String::from("k4"),
            String::from("2d"),
            String::from("n3"),
            String::from("TK"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_657() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "2u.VE.SO.SO.4M.RI",
        "2u.VE.SO.SO.4M.RI.Cj.0t.Y8.c1.27.Yt.E9",
        vec![
            String::from("Cj"),
            String::from("0t"),
            String::from("Y8"),
            String::from("c1"),
            String::from("27"),
            String::from("Yt"),
            String::from("E9"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_658() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "O4.EA.DO.2q.Zg.NQ.CK",
        "O4.EA.DO.2q.Zg.NQ.CK.sM.Zj.ly.z2.Mf.RP",
        vec![
            String::from("sM"),
            String::from("Zj"),
            String::from("ly"),
            String::from("z2"),
            String::from("Mf"),
            String::from("RP"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_659() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "PB.AN.gX.cn.rm.7j.os.Av",
        "PB.AN.gX.cn.rm.7j.os.Av.6v.2X.rH.wy.vA",
        vec![
            String::from("6v"),
            String::from("2X"),
            String::from("rH"),
            String::from("wy"),
            String::from("vA"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_660() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "0p.6r.D0.un.Rd.a9.Rg.gY.1P",
        "0p.6r.D0.un.Rd.a9.Rg.gY.1P.bQ.M9.wW.H8",
        vec![
            String::from("bQ"),
            String::from("M9"),
            String::from("wW"),
            String::from("H8"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_661() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "XJ.Co.Lq.wi.6q.qh.uU.cE.Xd.s9",
        "XJ.Co.Lq.wi.6q.qh.uU.cE.Xd.s9.uA.qx.c7",
        vec![String::from("uA"), String::from("qx"), String::from("c7")],
    );
}

#[test]
fn hiberella_auto_gen_test_662() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "AD.0X.6h.rV.9q.nj.6W.xg.rU.px.Yw",
        "AD.0X.6h.rV.9q.nj.6W.xg.rU.px.Yw.lw.aF",
        vec![String::from("lw"), String::from("aF")],
    );
}

#[test]
fn hiberella_auto_gen_test_663() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Np.zR.IX.gj.yT.TJ.5x.oV.9J.O8.ho.TO",
        "Np.zR.IX.gj.yT.TJ.5x.oV.9J.O8.ho.TO.KC",
        vec![String::from("KC")],
    );
}

#[test]
fn hiberella_auto_gen_test_664() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "HU",
        "HU.nr.oi.ge.7N.XU.1r.ND.eH.Lg.qO.fh.x9.uQ",
        vec![
            String::from("nr"),
            String::from("oi"),
            String::from("ge"),
            String::from("7N"),
            String::from("XU"),
            String::from("1r"),
            String::from("ND"),
            String::from("eH"),
            String::from("Lg"),
            String::from("qO"),
            String::from("fh"),
            String::from("x9"),
            String::from("uQ"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_665() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "FT.w4",
        "FT.w4.ee.5B.bJ.Pv.jd.qa.Kc.4Y.ZC.W6.MJ.Yb",
        vec![
            String::from("ee"),
            String::from("5B"),
            String::from("bJ"),
            String::from("Pv"),
            String::from("jd"),
            String::from("qa"),
            String::from("Kc"),
            String::from("4Y"),
            String::from("ZC"),
            String::from("W6"),
            String::from("MJ"),
            String::from("Yb"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_666() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "YT.pW.dt",
        "YT.pW.dt.5S.hF.3M.9o.V3.m6.jo.vn.Cp.iM.1G",
        vec![
            String::from("5S"),
            String::from("hF"),
            String::from("3M"),
            String::from("9o"),
            String::from("V3"),
            String::from("m6"),
            String::from("jo"),
            String::from("vn"),
            String::from("Cp"),
            String::from("iM"),
            String::from("1G"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_667() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "W7.dE.zF.LJ",
        "W7.dE.zF.LJ.Sl.Wn.pK.vp.L2.6B.6R.Ks.9Q.yw",
        vec![
            String::from("Sl"),
            String::from("Wn"),
            String::from("pK"),
            String::from("vp"),
            String::from("L2"),
            String::from("6B"),
            String::from("6R"),
            String::from("Ks"),
            String::from("9Q"),
            String::from("yw"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_668() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "LC.ug.rX.2N.uC",
        "LC.ug.rX.2N.uC.y4.dr.fj.lF.iz.iQ.lG.db.sX",
        vec![
            String::from("y4"),
            String::from("dr"),
            String::from("fj"),
            String::from("lF"),
            String::from("iz"),
            String::from("iQ"),
            String::from("lG"),
            String::from("db"),
            String::from("sX"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_669() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "ix.gV.aE.tJ.QC.RZ",
        "ix.gV.aE.tJ.QC.RZ.js.X4.iD.e8.ps.hs.Cs.AM",
        vec![
            String::from("js"),
            String::from("X4"),
            String::from("iD"),
            String::from("e8"),
            String::from("ps"),
            String::from("hs"),
            String::from("Cs"),
            String::from("AM"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_670() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "LQ.pw.2X.gV.wC.5U.4P",
        "LQ.pw.2X.gV.wC.5U.4P.hk.2u.DR.d4.Nz.aY.gg",
        vec![
            String::from("hk"),
            String::from("2u"),
            String::from("DR"),
            String::from("d4"),
            String::from("Nz"),
            String::from("aY"),
            String::from("gg"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_671() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "bE.SD.2G.A5.pJ.UX.i6.zb",
        "bE.SD.2G.A5.pJ.UX.i6.zb.1t.fn.ZO.vj.vk.U4",
        vec![
            String::from("1t"),
            String::from("fn"),
            String::from("ZO"),
            String::from("vj"),
            String::from("vk"),
            String::from("U4"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_672() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "NE.my.Pk.NK.jB.nL.9S.H9.an",
        "NE.my.Pk.NK.jB.nL.9S.H9.an.Sb.LK.B9.PM.hC",
        vec![
            String::from("Sb"),
            String::from("LK"),
            String::from("B9"),
            String::from("PM"),
            String::from("hC"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_673() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "7V.3W.Il.NX.H2.99.CD.yF.Gb.5B",
        "7V.3W.Il.NX.H2.99.CD.yF.Gb.5B.bv.0Q.Fq.nJ",
        vec![
            String::from("bv"),
            String::from("0Q"),
            String::from("Fq"),
            String::from("nJ"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_674() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "xh.QG.AY.0D.ic.k9.VG.3B.fK.od.y4",
        "xh.QG.AY.0D.ic.k9.VG.3B.fK.od.y4.GQ.eU.1a",
        vec![String::from("GQ"), String::from("eU"), String::from("1a")],
    );
}

#[test]
fn hiberella_auto_gen_test_675() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "uF.3p.13.wh.Oo.Z1.is.V8.D0.MN.AL.fy",
        "uF.3p.13.wh.Oo.Z1.is.V8.D0.MN.AL.fy.sA.NR",
        vec![String::from("sA"), String::from("NR")],
    );
}

#[test]
fn hiberella_auto_gen_test_676() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "JW.aS.wC.mv.V3.rF.qB.OI.mK.KQ.VY.X2.c9",
        "JW.aS.wC.mv.V3.rF.qB.OI.mK.KQ.VY.X2.c9.x1",
        vec![String::from("x1")],
    );
}

#[test]
fn hiberella_auto_gen_test_677() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "lr",
        "lr.1P.uE.xD.HU.VW.Uj.Qu.fv.Yc.Tu.q1.Jm.II.ib",
        vec![
            String::from("1P"),
            String::from("uE"),
            String::from("xD"),
            String::from("HU"),
            String::from("VW"),
            String::from("Uj"),
            String::from("Qu"),
            String::from("fv"),
            String::from("Yc"),
            String::from("Tu"),
            String::from("q1"),
            String::from("Jm"),
            String::from("II"),
            String::from("ib"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_678() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "4P.3l",
        "4P.3l.cc.4M.Ek.2m.lm.7c.5s.Et.HB.fy.zA.xZ.0i",
        vec![
            String::from("cc"),
            String::from("4M"),
            String::from("Ek"),
            String::from("2m"),
            String::from("lm"),
            String::from("7c"),
            String::from("5s"),
            String::from("Et"),
            String::from("HB"),
            String::from("fy"),
            String::from("zA"),
            String::from("xZ"),
            String::from("0i"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_679() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "wU.xf.Rx",
        "wU.xf.Rx.5x.74.14.3V.68.y4.uk.wU.pL.NB.bX.3Z",
        vec![
            String::from("5x"),
            String::from("74"),
            String::from("14"),
            String::from("3V"),
            String::from("68"),
            String::from("y4"),
            String::from("uk"),
            String::from("wU"),
            String::from("pL"),
            String::from("NB"),
            String::from("bX"),
            String::from("3Z"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_680() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "rP.Lv.gG.vo",
        "rP.Lv.gG.vo.Ue.ge.Vq.bT.9g.nt.7e.ZR.F2.lA.eH",
        vec![
            String::from("Ue"),
            String::from("ge"),
            String::from("Vq"),
            String::from("bT"),
            String::from("9g"),
            String::from("nt"),
            String::from("7e"),
            String::from("ZR"),
            String::from("F2"),
            String::from("lA"),
            String::from("eH"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_681() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "SS.aF.xh.UB.Xy",
        "SS.aF.xh.UB.Xy.Oq.fV.2j.s4.gI.1f.dM.qf.fk.SC",
        vec![
            String::from("Oq"),
            String::from("fV"),
            String::from("2j"),
            String::from("s4"),
            String::from("gI"),
            String::from("1f"),
            String::from("dM"),
            String::from("qf"),
            String::from("fk"),
            String::from("SC"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_682() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "hF.eZ.DA.mf.qn.1L",
        "hF.eZ.DA.mf.qn.1L.3J.MA.g5.Rh.VE.za.UW.gC.bb",
        vec![
            String::from("3J"),
            String::from("MA"),
            String::from("g5"),
            String::from("Rh"),
            String::from("VE"),
            String::from("za"),
            String::from("UW"),
            String::from("gC"),
            String::from("bb"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_683() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "yB.G8.eJ.Kj.CN.1y.2k",
        "yB.G8.eJ.Kj.CN.1y.2k.ok.fu.Qr.7j.uT.8i.It.fD",
        vec![
            String::from("ok"),
            String::from("fu"),
            String::from("Qr"),
            String::from("7j"),
            String::from("uT"),
            String::from("8i"),
            String::from("It"),
            String::from("fD"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_684() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "pz.ZY.Nl.kL.xF.EQ.9F.sK",
        "pz.ZY.Nl.kL.xF.EQ.9F.sK.4G.S3.ib.XK.97.WU.sw",
        vec![
            String::from("4G"),
            String::from("S3"),
            String::from("ib"),
            String::from("XK"),
            String::from("97"),
            String::from("WU"),
            String::from("sw"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_685() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "cP.xy.yI.Fd.kH.TH.NL.rC.oE",
        "cP.xy.yI.Fd.kH.TH.NL.rC.oE.RG.7A.5Y.aa.lc.We",
        vec![
            String::from("RG"),
            String::from("7A"),
            String::from("5Y"),
            String::from("aa"),
            String::from("lc"),
            String::from("We"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_686() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "2q.5a.UF.L3.WV.Or.mu.Sz.j3.ZB",
        "2q.5a.UF.L3.WV.Or.mu.Sz.j3.ZB.03.QS.Th.mj.mQ",
        vec![
            String::from("03"),
            String::from("QS"),
            String::from("Th"),
            String::from("mj"),
            String::from("mQ"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_687() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "9S.x9.IW.qq.Nw.tP.bI.i9.bG.Jf.TJ",
        "9S.x9.IW.qq.Nw.tP.bI.i9.bG.Jf.TJ.hO.e6.M7.64",
        vec![
            String::from("hO"),
            String::from("e6"),
            String::from("M7"),
            String::from("64"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_688() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "fu.eN.Hg.Bi.om.x8.nH.pJ.7O.c5.rX.fr",
        "fu.eN.Hg.Bi.om.x8.nH.pJ.7O.c5.rX.fr.Sd.bo.Kp",
        vec![String::from("Sd"), String::from("bo"), String::from("Kp")],
    );
}

#[test]
fn hiberella_auto_gen_test_689() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "zg.bl.LA.HR.DY.Gp.OW.W3.iY.RA.q9.Bf.bC",
        "zg.bl.LA.HR.DY.Gp.OW.W3.iY.RA.q9.Bf.bC.ap.Xk",
        vec![String::from("ap"), String::from("Xk")],
    );
}

#[test]
fn hiberella_auto_gen_test_690() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "5n.S7.1u.N2.1t.DG.rS.um.g9.mC.Dp.SS.Sa.uS",
        "5n.S7.1u.N2.1t.DG.rS.um.g9.mC.Dp.SS.Sa.uS.kC",
        vec![String::from("kC")],
    );
}

#[test]
fn hiberella_auto_gen_test_691() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "Gm", "Gm.aZ", vec![String::from("aZ")]);
}

#[test]
fn hiberella_auto_gen_test_692() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "WJ",
        "WJ.VN.VQ",
        vec![String::from("VN"), String::from("VQ")],
    );
}

#[test]
fn hiberella_auto_gen_test_693() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "3P.Gz", "3P.Gz.HX", vec![String::from("HX")]);
}

#[test]
fn hiberella_auto_gen_test_694() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "wh",
        "wh.UR.Ta.gD",
        vec![String::from("UR"), String::from("Ta"), String::from("gD")],
    );
}

#[test]
fn hiberella_auto_gen_test_695() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "X0.V0",
        "X0.V0.X2.cW",
        vec![String::from("X2"), String::from("cW")],
    );
}

#[test]
fn hiberella_auto_gen_test_696() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "99.D7.JB", "99.D7.JB.i8", vec![String::from("i8")]);
}

#[test]
fn hiberella_auto_gen_test_697() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "cc",
        "cc.WR.uf.oR.kx",
        vec![
            String::from("WR"),
            String::from("uf"),
            String::from("oR"),
            String::from("kx"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_698() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Xc.6E",
        "Xc.6E.uU.rc.Lz",
        vec![String::from("uU"), String::from("rc"), String::from("Lz")],
    );
}

#[test]
fn hiberella_auto_gen_test_699() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "km.G3.oD",
        "km.G3.oD.xG.Wb",
        vec![String::from("xG"), String::from("Wb")],
    );
}

#[test]
fn hiberella_auto_gen_test_700() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "iY.bN.AA.Yh",
        "iY.bN.AA.Yh.OT",
        vec![String::from("OT")],
    );
}

#[test]
fn hiberella_auto_gen_test_701() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "LX",
        "LX.xD.sd.qv.GU.fj",
        vec![
            String::from("xD"),
            String::from("sd"),
            String::from("qv"),
            String::from("GU"),
            String::from("fj"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_702() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "1X.12",
        "1X.12.B0.1g.Ub.DK",
        vec![
            String::from("B0"),
            String::from("1g"),
            String::from("Ub"),
            String::from("DK"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_703() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Le.qI.Qv",
        "Le.qI.Qv.US.PD.1r",
        vec![String::from("US"), String::from("PD"), String::from("1r")],
    );
}

#[test]
fn hiberella_auto_gen_test_704() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Zu.b2.Hv.OZ",
        "Zu.b2.Hv.OZ.y5.4o",
        vec![String::from("y5"), String::from("4o")],
    );
}

#[test]
fn hiberella_auto_gen_test_705() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "TH.7U.V6.jk.xC",
        "TH.7U.V6.jk.xC.3Z",
        vec![String::from("3Z")],
    );
}

#[test]
fn hiberella_auto_gen_test_706() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "bd",
        "bd.7S.dr.k6.sM.IT.uq",
        vec![
            String::from("7S"),
            String::from("dr"),
            String::from("k6"),
            String::from("sM"),
            String::from("IT"),
            String::from("uq"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_707() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "96.6w",
        "96.6w.hi.jY.VX.d5.MY",
        vec![
            String::from("hi"),
            String::from("jY"),
            String::from("VX"),
            String::from("d5"),
            String::from("MY"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_708() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Er.8E.Xx",
        "Er.8E.Xx.ZQ.4m.J5.Am",
        vec![
            String::from("ZQ"),
            String::from("4m"),
            String::from("J5"),
            String::from("Am"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_709() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "o9.sP.Xc.Vr",
        "o9.sP.Xc.Vr.k6.Eg.Kk",
        vec![String::from("k6"), String::from("Eg"), String::from("Kk")],
    );
}

#[test]
fn hiberella_auto_gen_test_710() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Rk.5h.kG.0H.xl",
        "Rk.5h.kG.0H.xl.bI.bd",
        vec![String::from("bI"), String::from("bd")],
    );
}

#[test]
fn hiberella_auto_gen_test_711() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "o0.sb.ol.hU.Ij.lg",
        "o0.sb.ol.hU.Ij.lg.UE",
        vec![String::from("UE")],
    );
}

#[test]
fn hiberella_auto_gen_test_712() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "tV",
        "tV.fH.3K.NW.TQ.GY.XJ.I4",
        vec![
            String::from("fH"),
            String::from("3K"),
            String::from("NW"),
            String::from("TQ"),
            String::from("GY"),
            String::from("XJ"),
            String::from("I4"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_713() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "yg.zZ",
        "yg.zZ.I8.tf.GJ.ZV.Xa.3P",
        vec![
            String::from("I8"),
            String::from("tf"),
            String::from("GJ"),
            String::from("ZV"),
            String::from("Xa"),
            String::from("3P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_714() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "t1.tj.rx",
        "t1.tj.rx.Am.h4.nX.nt.PE",
        vec![
            String::from("Am"),
            String::from("h4"),
            String::from("nX"),
            String::from("nt"),
            String::from("PE"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_715() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "vO.la.Z4.Ni",
        "vO.la.Z4.Ni.Ib.2M.XJ.eg",
        vec![
            String::from("Ib"),
            String::from("2M"),
            String::from("XJ"),
            String::from("eg"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_716() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "sO.GX.b8.8g.e0",
        "sO.GX.b8.8g.e0.9f.O0.Ku",
        vec![String::from("9f"), String::from("O0"), String::from("Ku")],
    );
}

#[test]
fn hiberella_auto_gen_test_717() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "p7.eY.TF.LW.Rr.1n",
        "p7.eY.TF.LW.Rr.1n.yD.gW",
        vec![String::from("yD"), String::from("gW")],
    );
}

#[test]
fn hiberella_auto_gen_test_718() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "FX.Qi.sx.Ji.RS.P7.ga",
        "FX.Qi.sx.Ji.RS.P7.ga.JT",
        vec![String::from("JT")],
    );
}

#[test]
fn hiberella_auto_gen_test_719() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "zn",
        "zn.f0.b5.p1.Jc.8z.iW.4Y.kN",
        vec![
            String::from("f0"),
            String::from("b5"),
            String::from("p1"),
            String::from("Jc"),
            String::from("8z"),
            String::from("iW"),
            String::from("4Y"),
            String::from("kN"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_720() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Ah.vd",
        "Ah.vd.ML.f8.Nm.0N.Q5.fo.GV",
        vec![
            String::from("ML"),
            String::from("f8"),
            String::from("Nm"),
            String::from("0N"),
            String::from("Q5"),
            String::from("fo"),
            String::from("GV"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_721() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "vy.hS.FZ",
        "vy.hS.FZ.Jx.pi.NI.rK.UM.1m",
        vec![
            String::from("Jx"),
            String::from("pi"),
            String::from("NI"),
            String::from("rK"),
            String::from("UM"),
            String::from("1m"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_722() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "7s.cf.tM.VI",
        "7s.cf.tM.VI.W3.Pt.3d.0u.JI",
        vec![
            String::from("W3"),
            String::from("Pt"),
            String::from("3d"),
            String::from("0u"),
            String::from("JI"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_723() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "CD.N9.Tp.dx.va",
        "CD.N9.Tp.dx.va.OD.mi.jc.5W",
        vec![
            String::from("OD"),
            String::from("mi"),
            String::from("jc"),
            String::from("5W"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_724() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "uJ.94.G8.gr.lA.zw",
        "uJ.94.G8.gr.lA.zw.G5.56.Um",
        vec![String::from("G5"), String::from("56"), String::from("Um")],
    );
}

#[test]
fn hiberella_auto_gen_test_725() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Vg.Gg.XC.a6.TF.rr.wU",
        "Vg.Gg.XC.a6.TF.rr.wU.iU.Hs",
        vec![String::from("iU"), String::from("Hs")],
    );
}

#[test]
fn hiberella_auto_gen_test_726() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "TM.aK.hg.sX.gl.6k.FB.xd",
        "TM.aK.hg.sX.gl.6k.FB.xd.gJ",
        vec![String::from("gJ")],
    );
}

#[test]
fn hiberella_auto_gen_test_727() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "aO",
        "aO.RN.ML.jd.W1.XQ.KI.OP.vD.nh",
        vec![
            String::from("RN"),
            String::from("ML"),
            String::from("jd"),
            String::from("W1"),
            String::from("XQ"),
            String::from("KI"),
            String::from("OP"),
            String::from("vD"),
            String::from("nh"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_728() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "ZE.jf",
        "ZE.jf.2N.Xz.Te.4u.co.cs.t8.47",
        vec![
            String::from("2N"),
            String::from("Xz"),
            String::from("Te"),
            String::from("4u"),
            String::from("co"),
            String::from("cs"),
            String::from("t8"),
            String::from("47"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_729() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "6S.Kd.zb",
        "6S.Kd.zb.4g.4Y.LB.h2.aR.Hc.94",
        vec![
            String::from("4g"),
            String::from("4Y"),
            String::from("LB"),
            String::from("h2"),
            String::from("aR"),
            String::from("Hc"),
            String::from("94"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_730() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "r0.jx.aq.zt",
        "r0.jx.aq.zt.bL.lu.0K.1s.JY.Sa",
        vec![
            String::from("bL"),
            String::from("lu"),
            String::from("0K"),
            String::from("1s"),
            String::from("JY"),
            String::from("Sa"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_731() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "e1.1T.ev.Wq.iZ",
        "e1.1T.ev.Wq.iZ.o9.v8.qF.E0.Jg",
        vec![
            String::from("o9"),
            String::from("v8"),
            String::from("qF"),
            String::from("E0"),
            String::from("Jg"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_732() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "WU.Xr.GL.ah.Rc.7J",
        "WU.Xr.GL.ah.Rc.7J.uC.RP.Ut.Ql",
        vec![
            String::from("uC"),
            String::from("RP"),
            String::from("Ut"),
            String::from("Ql"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_733() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "c6.ws.Mh.cd.MQ.jS.mn",
        "c6.ws.Mh.cd.MQ.jS.mn.Um.DG.eF",
        vec![String::from("Um"), String::from("DG"), String::from("eF")],
    );
}

#[test]
fn hiberella_auto_gen_test_734() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "m8.Nc.EF.MW.Pj.n9.Bu.zY",
        "m8.Nc.EF.MW.Pj.n9.Bu.zY.2A.8e",
        vec![String::from("2A"), String::from("8e")],
    );
}

#[test]
fn hiberella_auto_gen_test_735() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Cg.AR.HV.jK.4a.5E.GH.AB.LR",
        "Cg.AR.HV.jK.4a.5E.GH.AB.LR.iW",
        vec![String::from("iW")],
    );
}

#[test]
fn hiberella_auto_gen_test_736() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "rh",
        "rh.ta.xB.PN.S2.E5.wr.uz.OI.KW.cu",
        vec![
            String::from("ta"),
            String::from("xB"),
            String::from("PN"),
            String::from("S2"),
            String::from("E5"),
            String::from("wr"),
            String::from("uz"),
            String::from("OI"),
            String::from("KW"),
            String::from("cu"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_737() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "xy.v6",
        "xy.v6.fN.eh.xp.s3.Nq.8t.9V.LD.4L",
        vec![
            String::from("fN"),
            String::from("eh"),
            String::from("xp"),
            String::from("s3"),
            String::from("Nq"),
            String::from("8t"),
            String::from("9V"),
            String::from("LD"),
            String::from("4L"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_738() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Vl.gq.p4",
        "Vl.gq.p4.sp.Vi.uT.Pz.Hd.O2.Ce.mM",
        vec![
            String::from("sp"),
            String::from("Vi"),
            String::from("uT"),
            String::from("Pz"),
            String::from("Hd"),
            String::from("O2"),
            String::from("Ce"),
            String::from("mM"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_739() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "iC.X1.t6.45",
        "iC.X1.t6.45.QK.C5.El.h6.pW.rE.hQ",
        vec![
            String::from("QK"),
            String::from("C5"),
            String::from("El"),
            String::from("h6"),
            String::from("pW"),
            String::from("rE"),
            String::from("hQ"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_740() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "jD.iK.Vn.xs.TT",
        "jD.iK.Vn.xs.TT.sc.ES.gx.sb.Ch.rG",
        vec![
            String::from("sc"),
            String::from("ES"),
            String::from("gx"),
            String::from("sb"),
            String::from("Ch"),
            String::from("rG"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_741() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "ea.ib.Ve.eG.9x.qJ",
        "ea.ib.Ve.eG.9x.qJ.a3.49.fN.Jx.T2",
        vec![
            String::from("a3"),
            String::from("49"),
            String::from("fN"),
            String::from("Jx"),
            String::from("T2"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_742() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "ak.sS.eb.sr.NP.OY.gY",
        "ak.sS.eb.sr.NP.OY.gY.86.kP.mB.14",
        vec![
            String::from("86"),
            String::from("kP"),
            String::from("mB"),
            String::from("14"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_743() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "nk.IV.xX.4t.Ux.md.Tn.f0",
        "nk.IV.xX.4t.Ux.md.Tn.f0.Ec.kh.dG",
        vec![String::from("Ec"), String::from("kh"), String::from("dG")],
    );
}

#[test]
fn hiberella_auto_gen_test_744() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "ef.im.O4.Se.tw.V2.Tc.cq.x4",
        "ef.im.O4.Se.tw.V2.Tc.cq.x4.p6.mI",
        vec![String::from("p6"), String::from("mI")],
    );
}

#[test]
fn hiberella_auto_gen_test_745() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "WQ.OH.A0.mO.bV.ew.we.CW.4s.Oe",
        "WQ.OH.A0.mO.bV.ew.we.CW.4s.Oe.UZ",
        vec![String::from("UZ")],
    );
}

#[test]
fn hiberella_auto_gen_test_746() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "rm",
        "rm.ig.QT.JP.m2.Xj.dp.CG.JZ.kN.s8.vx",
        vec![
            String::from("ig"),
            String::from("QT"),
            String::from("JP"),
            String::from("m2"),
            String::from("Xj"),
            String::from("dp"),
            String::from("CG"),
            String::from("JZ"),
            String::from("kN"),
            String::from("s8"),
            String::from("vx"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_747() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "C4.9y",
        "C4.9y.2i.QP.bS.sy.me.ye.Pg.ei.Bv.za",
        vec![
            String::from("2i"),
            String::from("QP"),
            String::from("bS"),
            String::from("sy"),
            String::from("me"),
            String::from("ye"),
            String::from("Pg"),
            String::from("ei"),
            String::from("Bv"),
            String::from("za"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_748() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "h8.1y.db",
        "h8.1y.db.qj.QO.Vj.Fm.2n.0t.vS.c5.p7",
        vec![
            String::from("qj"),
            String::from("QO"),
            String::from("Vj"),
            String::from("Fm"),
            String::from("2n"),
            String::from("0t"),
            String::from("vS"),
            String::from("c5"),
            String::from("p7"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_749() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "qX.PW.s1.sf",
        "qX.PW.s1.sf.8j.4A.oV.jN.ir.JG.XS.sq",
        vec![
            String::from("8j"),
            String::from("4A"),
            String::from("oV"),
            String::from("jN"),
            String::from("ir"),
            String::from("JG"),
            String::from("XS"),
            String::from("sq"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_750() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "cS.sc.Y3.IT.Mv",
        "cS.sc.Y3.IT.Mv.AN.yV.Y0.k8.MN.2t.Py",
        vec![
            String::from("AN"),
            String::from("yV"),
            String::from("Y0"),
            String::from("k8"),
            String::from("MN"),
            String::from("2t"),
            String::from("Py"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_751() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "ZT.6e.ab.tp.fT.TD",
        "ZT.6e.ab.tp.fT.TD.fd.Dn.qw.VM.WF.0F",
        vec![
            String::from("fd"),
            String::from("Dn"),
            String::from("qw"),
            String::from("VM"),
            String::from("WF"),
            String::from("0F"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_752() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "mk.JY.6w.hy.Om.7T.Br",
        "mk.JY.6w.hy.Om.7T.Br.r9.Fw.cj.fL.0H",
        vec![
            String::from("r9"),
            String::from("Fw"),
            String::from("cj"),
            String::from("fL"),
            String::from("0H"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_753() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Hl.m1.u3.hP.7F.Aj.wM.bg",
        "Hl.m1.u3.hP.7F.Aj.wM.bg.vj.PL.nK.Eo",
        vec![
            String::from("vj"),
            String::from("PL"),
            String::from("nK"),
            String::from("Eo"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_754() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Ie.qH.PX.OP.Kf.l2.Ym.UY.U8",
        "Ie.qH.PX.OP.Kf.l2.Ym.UY.U8.Tj.bB.0W",
        vec![String::from("Tj"), String::from("bB"), String::from("0W")],
    );
}

#[test]
fn hiberella_auto_gen_test_755() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "48.rT.yf.LK.4n.Oi.oZ.8P.Hm.Rq",
        "48.rT.yf.LK.4n.Oi.oZ.8P.Hm.Rq.EV.wU",
        vec![String::from("EV"), String::from("wU")],
    );
}

#[test]
fn hiberella_auto_gen_test_756() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "IZ.Dk.sN.rO.8R.WB.AJ.4D.QX.Lr.kP",
        "IZ.Dk.sN.rO.8R.WB.AJ.4D.QX.Lr.kP.qj",
        vec![String::from("qj")],
    );
}

#[test]
fn hiberella_auto_gen_test_757() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "RA",
        "RA.k3.AR.Ck.dj.eB.1W.B2.AV.5g.Zx.WG.QC",
        vec![
            String::from("k3"),
            String::from("AR"),
            String::from("Ck"),
            String::from("dj"),
            String::from("eB"),
            String::from("1W"),
            String::from("B2"),
            String::from("AV"),
            String::from("5g"),
            String::from("Zx"),
            String::from("WG"),
            String::from("QC"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_758() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "dv.OH",
        "dv.OH.YB.3j.TN.Vp.1s.Wk.k0.Kw.s3.4n.HZ",
        vec![
            String::from("YB"),
            String::from("3j"),
            String::from("TN"),
            String::from("Vp"),
            String::from("1s"),
            String::from("Wk"),
            String::from("k0"),
            String::from("Kw"),
            String::from("s3"),
            String::from("4n"),
            String::from("HZ"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_759() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "1J.BF.AU",
        "1J.BF.AU.X7.c5.17.4F.Hy.SR.wL.RM.uJ.hA",
        vec![
            String::from("X7"),
            String::from("c5"),
            String::from("17"),
            String::from("4F"),
            String::from("Hy"),
            String::from("SR"),
            String::from("wL"),
            String::from("RM"),
            String::from("uJ"),
            String::from("hA"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_760() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "6P.XQ.Io.CF",
        "6P.XQ.Io.CF.Z2.lr.Oo.Iy.QZ.PP.ND.wx.Tv",
        vec![
            String::from("Z2"),
            String::from("lr"),
            String::from("Oo"),
            String::from("Iy"),
            String::from("QZ"),
            String::from("PP"),
            String::from("ND"),
            String::from("wx"),
            String::from("Tv"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_761() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "fl.xX.Jq.es.Pk",
        "fl.xX.Jq.es.Pk.AL.XS.NZ.my.qT.K9.VZ.ap",
        vec![
            String::from("AL"),
            String::from("XS"),
            String::from("NZ"),
            String::from("my"),
            String::from("qT"),
            String::from("K9"),
            String::from("VZ"),
            String::from("ap"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_762() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Vo.Wx.Y5.YV.rX.pF",
        "Vo.Wx.Y5.YV.rX.pF.zM.pV.0e.CW.rC.qa.TT",
        vec![
            String::from("zM"),
            String::from("pV"),
            String::from("0e"),
            String::from("CW"),
            String::from("rC"),
            String::from("qa"),
            String::from("TT"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_763() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "8w.IV.zl.ha.zh.h1.N1",
        "8w.IV.zl.ha.zh.h1.N1.eE.Bt.2u.bg.7J.uR",
        vec![
            String::from("eE"),
            String::from("Bt"),
            String::from("2u"),
            String::from("bg"),
            String::from("7J"),
            String::from("uR"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_764() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "mP.7x.QF.P1.1k.2y.Me.e9",
        "mP.7x.QF.P1.1k.2y.Me.e9.0n.bh.vJ.0e.lC",
        vec![
            String::from("0n"),
            String::from("bh"),
            String::from("vJ"),
            String::from("0e"),
            String::from("lC"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_765() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "LT.Ie.dS.LZ.l9.7F.VP.LR.Y9",
        "LT.Ie.dS.LZ.l9.7F.VP.LR.Y9.9t.6Q.NK.2Y",
        vec![
            String::from("9t"),
            String::from("6Q"),
            String::from("NK"),
            String::from("2Y"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_766() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "RC.41.jU.HY.zH.nd.jz.YV.ii.Yi",
        "RC.41.jU.HY.zH.nd.jz.YV.ii.Yi.v1.w2.MB",
        vec![String::from("v1"), String::from("w2"), String::from("MB")],
    );
}

#[test]
fn hiberella_auto_gen_test_767() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "1D.6u.RU.8W.Vi.Te.0i.4g.uY.xz.td",
        "1D.6u.RU.8W.Vi.Te.0i.4g.uY.xz.td.vN.1K",
        vec![String::from("vN"), String::from("1K")],
    );
}

#[test]
fn hiberella_auto_gen_test_768() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "hR.hG.Gh.2u.rd.eh.JB.E5.uR.f5.2P.BC",
        "hR.hG.Gh.2u.rd.eh.JB.E5.uR.f5.2P.BC.YP",
        vec![String::from("YP")],
    );
}

#[test]
fn hiberella_auto_gen_test_769() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Si",
        "Si.6h.I2.mz.J4.wa.pb.Xl.Y2.Tp.VC.90.VJ.h6",
        vec![
            String::from("6h"),
            String::from("I2"),
            String::from("mz"),
            String::from("J4"),
            String::from("wa"),
            String::from("pb"),
            String::from("Xl"),
            String::from("Y2"),
            String::from("Tp"),
            String::from("VC"),
            String::from("90"),
            String::from("VJ"),
            String::from("h6"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_770() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "aK.xe",
        "aK.xe.7i.sI.wl.E6.3F.ac.oi.SI.6Y.B4.Fj.V3",
        vec![
            String::from("7i"),
            String::from("sI"),
            String::from("wl"),
            String::from("E6"),
            String::from("3F"),
            String::from("ac"),
            String::from("oi"),
            String::from("SI"),
            String::from("6Y"),
            String::from("B4"),
            String::from("Fj"),
            String::from("V3"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_771() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "p5.YE.7Y",
        "p5.YE.7Y.13.Kw.3P.fw.8H.OK.LL.Bq.ek.1D.dD",
        vec![
            String::from("13"),
            String::from("Kw"),
            String::from("3P"),
            String::from("fw"),
            String::from("8H"),
            String::from("OK"),
            String::from("LL"),
            String::from("Bq"),
            String::from("ek"),
            String::from("1D"),
            String::from("dD"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_772() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "X8.ny.eA.eK",
        "X8.ny.eA.eK.QJ.sD.wj.4A.Cx.ZM.NH.W3.A9.gg",
        vec![
            String::from("QJ"),
            String::from("sD"),
            String::from("wj"),
            String::from("4A"),
            String::from("Cx"),
            String::from("ZM"),
            String::from("NH"),
            String::from("W3"),
            String::from("A9"),
            String::from("gg"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_773() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "L1.5X.1N.3r.XG",
        "L1.5X.1N.3r.XG.Wy.Up.vR.WP.0n.wH.J9.tb.Zq",
        vec![
            String::from("Wy"),
            String::from("Up"),
            String::from("vR"),
            String::from("WP"),
            String::from("0n"),
            String::from("wH"),
            String::from("J9"),
            String::from("tb"),
            String::from("Zq"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_774() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "zO.rZ.9P.hL.hW.VW",
        "zO.rZ.9P.hL.hW.VW.Yf.T8.Qg.z7.PF.3U.nP.Ck",
        vec![
            String::from("Yf"),
            String::from("T8"),
            String::from("Qg"),
            String::from("z7"),
            String::from("PF"),
            String::from("3U"),
            String::from("nP"),
            String::from("Ck"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_775() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "rK.ZE.De.QT.cZ.FV.Gx",
        "rK.ZE.De.QT.cZ.FV.Gx.6W.hz.Ry.br.RE.cR.FO",
        vec![
            String::from("6W"),
            String::from("hz"),
            String::from("Ry"),
            String::from("br"),
            String::from("RE"),
            String::from("cR"),
            String::from("FO"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_776() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Br.UA.UT.Z0.u8.UL.dw.Lg",
        "Br.UA.UT.Z0.u8.UL.dw.Lg.d5.EL.Tp.qe.vg.iV",
        vec![
            String::from("d5"),
            String::from("EL"),
            String::from("Tp"),
            String::from("qe"),
            String::from("vg"),
            String::from("iV"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_777() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "KU.ir.0I.4J.GM.3s.ap.P8.iH",
        "KU.ir.0I.4J.GM.3s.ap.P8.iH.8F.gv.bi.zM.GX",
        vec![
            String::from("8F"),
            String::from("gv"),
            String::from("bi"),
            String::from("zM"),
            String::from("GX"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_778() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "oT.DQ.OT.1O.AY.it.wz.Tx.b4.MG",
        "oT.DQ.OT.1O.AY.it.wz.Tx.b4.MG.CS.mx.zz.oH",
        vec![
            String::from("CS"),
            String::from("mx"),
            String::from("zz"),
            String::from("oH"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_779() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "T2.yn.eW.gD.k3.7G.km.g6.sI.Mf.2W",
        "T2.yn.eW.gD.k3.7G.km.g6.sI.Mf.2W.Jj.dS.Fo",
        vec![String::from("Jj"), String::from("dS"), String::from("Fo")],
    );
}

#[test]
fn hiberella_auto_gen_test_780() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Wj.Fc.Me.TU.fb.HS.vl.2J.v7.3p.FF.Zx",
        "Wj.Fc.Me.TU.fb.HS.vl.2J.v7.3p.FF.Zx.bU.bo",
        vec![String::from("bU"), String::from("bo")],
    );
}

#[test]
fn hiberella_auto_gen_test_781() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Gy.p0.9j.1u.A4.N7.Tt.If.NP.fH.nY.su.GJ",
        "Gy.p0.9j.1u.A4.N7.Tt.If.NP.fH.nY.su.GJ.gp",
        vec![String::from("gp")],
    );
}

#[test]
fn hiberella_auto_gen_test_782() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "cS",
        "cS.cp.Mv.Xh.5S.xp.7P.mS.y1.n6.Oa.W9.Au.Wu.jO",
        vec![
            String::from("cp"),
            String::from("Mv"),
            String::from("Xh"),
            String::from("5S"),
            String::from("xp"),
            String::from("7P"),
            String::from("mS"),
            String::from("y1"),
            String::from("n6"),
            String::from("Oa"),
            String::from("W9"),
            String::from("Au"),
            String::from("Wu"),
            String::from("jO"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_783() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "7D.Pc",
        "7D.Pc.dz.Ro.hb.ur.Uz.7F.tO.9C.vV.bx.pB.fV.GC",
        vec![
            String::from("dz"),
            String::from("Ro"),
            String::from("hb"),
            String::from("ur"),
            String::from("Uz"),
            String::from("7F"),
            String::from("tO"),
            String::from("9C"),
            String::from("vV"),
            String::from("bx"),
            String::from("pB"),
            String::from("fV"),
            String::from("GC"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_784() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "pD.9t.a6",
        "pD.9t.a6.Me.rj.hh.13.e7.pS.Fc.Po.Jr.gc.0F.QP",
        vec![
            String::from("Me"),
            String::from("rj"),
            String::from("hh"),
            String::from("13"),
            String::from("e7"),
            String::from("pS"),
            String::from("Fc"),
            String::from("Po"),
            String::from("Jr"),
            String::from("gc"),
            String::from("0F"),
            String::from("QP"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_785() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "ul.qq.rV.gF",
        "ul.qq.rV.gF.eq.KK.Dz.eO.tP.Pl.4I.eL.Ph.YL.4K",
        vec![
            String::from("eq"),
            String::from("KK"),
            String::from("Dz"),
            String::from("eO"),
            String::from("tP"),
            String::from("Pl"),
            String::from("4I"),
            String::from("eL"),
            String::from("Ph"),
            String::from("YL"),
            String::from("4K"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_786() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "T7.Ak.EK.CK.8P",
        "T7.Ak.EK.CK.8P.7k.Ny.AS.o7.XE.wb.76.8C.Tb.Y5",
        vec![
            String::from("7k"),
            String::from("Ny"),
            String::from("AS"),
            String::from("o7"),
            String::from("XE"),
            String::from("wb"),
            String::from("76"),
            String::from("8C"),
            String::from("Tb"),
            String::from("Y5"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_787() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "5w.QN.fw.Fw.SR.SM",
        "5w.QN.fw.Fw.SR.SM.UM.b7.ON.Lj.Ne.Sv.MS.a7.Ku",
        vec![
            String::from("UM"),
            String::from("b7"),
            String::from("ON"),
            String::from("Lj"),
            String::from("Ne"),
            String::from("Sv"),
            String::from("MS"),
            String::from("a7"),
            String::from("Ku"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_788() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "UG.Bf.bB.q0.2P.of.Sb",
        "UG.Bf.bB.q0.2P.of.Sb.wl.7I.gH.7h.7N.Bc.VI.oL",
        vec![
            String::from("wl"),
            String::from("7I"),
            String::from("gH"),
            String::from("7h"),
            String::from("7N"),
            String::from("Bc"),
            String::from("VI"),
            String::from("oL"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_789() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "JO.5n.Ku.0f.5L.nZ.JO.pS",
        "JO.5n.Ku.0f.5L.nZ.JO.pS.nn.au.gq.ri.u6.uP.pJ",
        vec![
            String::from("nn"),
            String::from("au"),
            String::from("gq"),
            String::from("ri"),
            String::from("u6"),
            String::from("uP"),
            String::from("pJ"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_790() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "ym.kR.xR.KD.P7.Jw.xL.Sd.Bb",
        "ym.kR.xR.KD.P7.Jw.xL.Sd.Bb.9g.UP.i6.dI.sf.qa",
        vec![
            String::from("9g"),
            String::from("UP"),
            String::from("i6"),
            String::from("dI"),
            String::from("sf"),
            String::from("qa"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_791() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "ZV.0m.7W.dY.4D.m3.rG.GH.zp.sq",
        "ZV.0m.7W.dY.4D.m3.rG.GH.zp.sq.YT.fu.e6.Mm.jA",
        vec![
            String::from("YT"),
            String::from("fu"),
            String::from("e6"),
            String::from("Mm"),
            String::from("jA"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_792() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "QO.ak.pL.Nz.Tc.rp.5h.sE.l1.1d.UA",
        "QO.ak.pL.Nz.Tc.rp.5h.sE.l1.1d.UA.IF.uh.Gv.El",
        vec![
            String::from("IF"),
            String::from("uh"),
            String::from("Gv"),
            String::from("El"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_793() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Nz.NO.Hn.5A.1P.XT.LK.W8.Gw.me.sk.r8",
        "Nz.NO.Hn.5A.1P.XT.LK.W8.Gw.me.sk.r8.KS.tS.kJ",
        vec![String::from("KS"), String::from("tS"), String::from("kJ")],
    );
}

#[test]
fn hiberella_auto_gen_test_794() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "YF.QP.Ol.Ya.sK.Lk.f1.Tq.SE.E0.cR.hb.vw",
        "YF.QP.Ol.Ya.sK.Lk.f1.Tq.SE.E0.cR.hb.vw.Ei.yT",
        vec![String::from("Ei"), String::from("yT")],
    );
}

#[test]
fn hiberella_auto_gen_test_795() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "bO.lj.pp.Dg.9T.wN.Vn.03.6p.Mt.LS.Hn.RH.lD",
        "bO.lj.pp.Dg.9T.wN.Vn.03.6p.Mt.LS.Hn.RH.lD.Hi",
        vec![String::from("Hi")],
    );
}

#[test]
fn hiberella_auto_gen_test_796() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "jL", "jL.dP", vec![String::from("dP")]);
}

#[test]
fn hiberella_auto_gen_test_797() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "JK",
        "JK.ag.dB",
        vec![String::from("ag"), String::from("dB")],
    );
}

#[test]
fn hiberella_auto_gen_test_798() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "p7.Dc", "p7.Dc.jm", vec![String::from("jm")]);
}

#[test]
fn hiberella_auto_gen_test_799() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "sv",
        "sv.Mh.Yc.yV",
        vec![String::from("Mh"), String::from("Yc"), String::from("yV")],
    );
}

#[test]
fn hiberella_auto_gen_test_800() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Hi.jC",
        "Hi.jC.Po.HR",
        vec![String::from("Po"), String::from("HR")],
    );
}

#[test]
fn hiberella_auto_gen_test_801() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "7P.wf.DC", "7P.wf.DC.Wq", vec![String::from("Wq")]);
}

#[test]
fn hiberella_auto_gen_test_802() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "x2",
        "x2.qg.Ce.9N.Q6",
        vec![
            String::from("qg"),
            String::from("Ce"),
            String::from("9N"),
            String::from("Q6"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_803() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "6w.Dy",
        "6w.Dy.UL.Wy.qN",
        vec![String::from("UL"), String::from("Wy"), String::from("qN")],
    );
}

#[test]
fn hiberella_auto_gen_test_804() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "6D.nD.Cg",
        "6D.nD.Cg.U9.Yp",
        vec![String::from("U9"), String::from("Yp")],
    );
}

#[test]
fn hiberella_auto_gen_test_805() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "e7.es.lS.km",
        "e7.es.lS.km.6S",
        vec![String::from("6S")],
    );
}

#[test]
fn hiberella_auto_gen_test_806() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "1c",
        "1c.L8.ux.SZ.tn.6v",
        vec![
            String::from("L8"),
            String::from("ux"),
            String::from("SZ"),
            String::from("tn"),
            String::from("6v"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_807() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Zb.FR",
        "Zb.FR.T9.sL.Ei.UG",
        vec![
            String::from("T9"),
            String::from("sL"),
            String::from("Ei"),
            String::from("UG"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_808() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "aD.T3.ka",
        "aD.T3.ka.Z6.ZK.o5",
        vec![String::from("Z6"), String::from("ZK"), String::from("o5")],
    );
}

#[test]
fn hiberella_auto_gen_test_809() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Nj.s0.BX.Ml",
        "Nj.s0.BX.Ml.d6.8T",
        vec![String::from("d6"), String::from("8T")],
    );
}

#[test]
fn hiberella_auto_gen_test_810() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "lH.5J.uf.YM.61",
        "lH.5J.uf.YM.61.m4",
        vec![String::from("m4")],
    );
}

#[test]
fn hiberella_auto_gen_test_811() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "sz",
        "sz.Z1.Jf.79.AL.r3.rR",
        vec![
            String::from("Z1"),
            String::from("Jf"),
            String::from("79"),
            String::from("AL"),
            String::from("r3"),
            String::from("rR"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_812() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "gh.ww",
        "gh.ww.TL.im.UN.za.mc",
        vec![
            String::from("TL"),
            String::from("im"),
            String::from("UN"),
            String::from("za"),
            String::from("mc"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_813() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "CN.Fw.At",
        "CN.Fw.At.Kv.z9.ru.Gj",
        vec![
            String::from("Kv"),
            String::from("z9"),
            String::from("ru"),
            String::from("Gj"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_814() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "pl.9j.js.ya",
        "pl.9j.js.ya.KI.J9.mD",
        vec![String::from("KI"), String::from("J9"), String::from("mD")],
    );
}

#[test]
fn hiberella_auto_gen_test_815() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Aw.ib.2A.fk.Uq",
        "Aw.ib.2A.fk.Uq.yc.Br",
        vec![String::from("yc"), String::from("Br")],
    );
}

#[test]
fn hiberella_auto_gen_test_816() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "z5.uK.Jk.HM.VW.zW",
        "z5.uK.Jk.HM.VW.zW.v9",
        vec![String::from("v9")],
    );
}

#[test]
fn hiberella_auto_gen_test_817() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Rb",
        "Rb.SN.bN.i5.AR.se.lK.Ka",
        vec![
            String::from("SN"),
            String::from("bN"),
            String::from("i5"),
            String::from("AR"),
            String::from("se"),
            String::from("lK"),
            String::from("Ka"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_818() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Be.Lj",
        "Be.Lj.5Y.uY.bO.kU.8b.Ex",
        vec![
            String::from("5Y"),
            String::from("uY"),
            String::from("bO"),
            String::from("kU"),
            String::from("8b"),
            String::from("Ex"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_819() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Zf.K3.l2",
        "Zf.K3.l2.N6.rM.L6.GV.c2",
        vec![
            String::from("N6"),
            String::from("rM"),
            String::from("L6"),
            String::from("GV"),
            String::from("c2"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_820() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "XL.p9.5j.LR",
        "XL.p9.5j.LR.lP.OH.PH.o5",
        vec![
            String::from("lP"),
            String::from("OH"),
            String::from("PH"),
            String::from("o5"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_821() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "uL.O0.2P.FT.Qu",
        "uL.O0.2P.FT.Qu.qj.r7.rr",
        vec![String::from("qj"), String::from("r7"), String::from("rr")],
    );
}

#[test]
fn hiberella_auto_gen_test_822() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Nn.in.Gd.Rq.n9.FO",
        "Nn.in.Gd.Rq.n9.FO.MN.er",
        vec![String::from("MN"), String::from("er")],
    );
}

#[test]
fn hiberella_auto_gen_test_823() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "gY.g7.e3.aL.QO.EG.Mg",
        "gY.g7.e3.aL.QO.EG.Mg.hg",
        vec![String::from("hg")],
    );
}

#[test]
fn hiberella_auto_gen_test_824() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "FV",
        "FV.Nj.9N.gh.8Q.B5.vV.I9.P4",
        vec![
            String::from("Nj"),
            String::from("9N"),
            String::from("gh"),
            String::from("8Q"),
            String::from("B5"),
            String::from("vV"),
            String::from("I9"),
            String::from("P4"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_825() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "IE.7Y",
        "IE.7Y.Al.TA.rm.5I.LI.Jp.aj",
        vec![
            String::from("Al"),
            String::from("TA"),
            String::from("rm"),
            String::from("5I"),
            String::from("LI"),
            String::from("Jp"),
            String::from("aj"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_826() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "WY.D5.WN",
        "WY.D5.WN.uP.TN.kQ.g5.l4.fl",
        vec![
            String::from("uP"),
            String::from("TN"),
            String::from("kQ"),
            String::from("g5"),
            String::from("l4"),
            String::from("fl"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_827() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "87.C5.ul.9n",
        "87.C5.ul.9n.Xb.Us.vu.ml.oE",
        vec![
            String::from("Xb"),
            String::from("Us"),
            String::from("vu"),
            String::from("ml"),
            String::from("oE"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_828() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "OX.yM.SZ.Fz.2l",
        "OX.yM.SZ.Fz.2l.8F.zv.VW.AY",
        vec![
            String::from("8F"),
            String::from("zv"),
            String::from("VW"),
            String::from("AY"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_829() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "XU.UK.PZ.ys.NU.7h",
        "XU.UK.PZ.ys.NU.7h.LF.qO.bJ",
        vec![String::from("LF"), String::from("qO"), String::from("bJ")],
    );
}

#[test]
fn hiberella_auto_gen_test_830() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "TR.aB.KS.Pl.Uf.uo.cT",
        "TR.aB.KS.Pl.Uf.uo.cT.4D.I6",
        vec![String::from("4D"), String::from("I6")],
    );
}

#[test]
fn hiberella_auto_gen_test_831() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "io.B9.3c.vq.kO.r9.w2.GF",
        "io.B9.3c.vq.kO.r9.w2.GF.S6",
        vec![String::from("S6")],
    );
}

#[test]
fn hiberella_auto_gen_test_832() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Jd",
        "Jd.oV.Pf.Eq.ca.A1.FP.qo.Nd.jv",
        vec![
            String::from("oV"),
            String::from("Pf"),
            String::from("Eq"),
            String::from("ca"),
            String::from("A1"),
            String::from("FP"),
            String::from("qo"),
            String::from("Nd"),
            String::from("jv"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_833() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "xH.Cn",
        "xH.Cn.Mo.fw.87.Sr.PL.Tu.x2.en",
        vec![
            String::from("Mo"),
            String::from("fw"),
            String::from("87"),
            String::from("Sr"),
            String::from("PL"),
            String::from("Tu"),
            String::from("x2"),
            String::from("en"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_834() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "0R.gI.gZ",
        "0R.gI.gZ.OS.90.vP.Gf.PZ.Ww.gy",
        vec![
            String::from("OS"),
            String::from("90"),
            String::from("vP"),
            String::from("Gf"),
            String::from("PZ"),
            String::from("Ww"),
            String::from("gy"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_835() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "OT.Zo.dk.df",
        "OT.Zo.dk.df.UR.Ol.Mg.uL.jD.gL",
        vec![
            String::from("UR"),
            String::from("Ol"),
            String::from("Mg"),
            String::from("uL"),
            String::from("jD"),
            String::from("gL"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_836() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "qq.zc.RN.A5.AN",
        "qq.zc.RN.A5.AN.Kv.fU.iX.dU.44",
        vec![
            String::from("Kv"),
            String::from("fU"),
            String::from("iX"),
            String::from("dU"),
            String::from("44"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_837() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Hx.yH.HC.Ft.2w.rA",
        "Hx.yH.HC.Ft.2w.rA.lL.I7.0T.3w",
        vec![
            String::from("lL"),
            String::from("I7"),
            String::from("0T"),
            String::from("3w"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_838() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "AU.rk.Rx.OO.MG.Ni.Gb",
        "AU.rk.Rx.OO.MG.Ni.Gb.8M.YO.96",
        vec![String::from("8M"), String::from("YO"), String::from("96")],
    );
}

#[test]
fn hiberella_auto_gen_test_839() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "fK.vx.wz.ga.WH.yF.qQ.hT",
        "fK.vx.wz.ga.WH.yF.qQ.hT.fF.ks",
        vec![String::from("fF"), String::from("ks")],
    );
}

#[test]
fn hiberella_auto_gen_test_840() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "qw.md.7C.dl.4H.uB.7N.1h.kL",
        "qw.md.7C.dl.4H.uB.7N.1h.kL.C9",
        vec![String::from("C9")],
    );
}

#[test]
fn hiberella_auto_gen_test_841() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "3W",
        "3W.8g.x4.PP.Ec.o9.hw.rD.F1.Jw.1U",
        vec![
            String::from("8g"),
            String::from("x4"),
            String::from("PP"),
            String::from("Ec"),
            String::from("o9"),
            String::from("hw"),
            String::from("rD"),
            String::from("F1"),
            String::from("Jw"),
            String::from("1U"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_842() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "H1.BR",
        "H1.BR.bG.Dq.gu.LY.ab.ZZ.RS.i7.dc",
        vec![
            String::from("bG"),
            String::from("Dq"),
            String::from("gu"),
            String::from("LY"),
            String::from("ab"),
            String::from("ZZ"),
            String::from("RS"),
            String::from("i7"),
            String::from("dc"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_843() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "j4.8X.a9",
        "j4.8X.a9.g5.zt.PB.VG.yZ.6k.dZ.m7",
        vec![
            String::from("g5"),
            String::from("zt"),
            String::from("PB"),
            String::from("VG"),
            String::from("yZ"),
            String::from("6k"),
            String::from("dZ"),
            String::from("m7"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_844() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "jv.J8.u0.hy",
        "jv.J8.u0.hy.Hy.m3.Ju.LB.N9.gD.rE",
        vec![
            String::from("Hy"),
            String::from("m3"),
            String::from("Ju"),
            String::from("LB"),
            String::from("N9"),
            String::from("gD"),
            String::from("rE"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_845() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "NT.CX.Ra.PJ.Ll",
        "NT.CX.Ra.PJ.Ll.aR.0N.EO.zR.Dk.RL",
        vec![
            String::from("aR"),
            String::from("0N"),
            String::from("EO"),
            String::from("zR"),
            String::from("Dk"),
            String::from("RL"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_846() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "qY.Us.IP.aD.nx.Em",
        "qY.Us.IP.aD.nx.Em.VA.y3.Fb.oF.Vf",
        vec![
            String::from("VA"),
            String::from("y3"),
            String::from("Fb"),
            String::from("oF"),
            String::from("Vf"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_847() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "BM.a6.WZ.A9.o3.P7.j0",
        "BM.a6.WZ.A9.o3.P7.j0.LL.j4.B3.gd",
        vec![
            String::from("LL"),
            String::from("j4"),
            String::from("B3"),
            String::from("gd"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_848() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "C9.l1.nj.6q.zP.VX.zG.Ir",
        "C9.l1.nj.6q.zP.VX.zG.Ir.Fk.9E.fl",
        vec![String::from("Fk"), String::from("9E"), String::from("fl")],
    );
}

#[test]
fn hiberella_auto_gen_test_849() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "uk.xb.QS.Hb.i4.E5.5T.rt.LO",
        "uk.xb.QS.Hb.i4.E5.5T.rt.LO.Jf.WI",
        vec![String::from("Jf"), String::from("WI")],
    );
}

#[test]
fn hiberella_auto_gen_test_850() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "h0.cR.Hz.Kl.q1.HF.T8.hb.Fj.Xg",
        "h0.cR.Hz.Kl.q1.HF.T8.hb.Fj.Xg.G0",
        vec![String::from("G0")],
    );
}

#[test]
fn hiberella_auto_gen_test_851() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "aC",
        "aC.rk.vc.4a.ba.Em.2T.cM.Oc.ii.dy.6i",
        vec![
            String::from("rk"),
            String::from("vc"),
            String::from("4a"),
            String::from("ba"),
            String::from("Em"),
            String::from("2T"),
            String::from("cM"),
            String::from("Oc"),
            String::from("ii"),
            String::from("dy"),
            String::from("6i"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_852() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "wQ.of",
        "wQ.of.8h.aT.1H.Je.IX.SN.ko.Cq.xC.XQ",
        vec![
            String::from("8h"),
            String::from("aT"),
            String::from("1H"),
            String::from("Je"),
            String::from("IX"),
            String::from("SN"),
            String::from("ko"),
            String::from("Cq"),
            String::from("xC"),
            String::from("XQ"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_853() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "hk.lv.px",
        "hk.lv.px.Dp.6o.0g.XK.S5.LZ.D0.KH.tt",
        vec![
            String::from("Dp"),
            String::from("6o"),
            String::from("0g"),
            String::from("XK"),
            String::from("S5"),
            String::from("LZ"),
            String::from("D0"),
            String::from("KH"),
            String::from("tt"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_854() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "pa.fR.UH.5Y",
        "pa.fR.UH.5Y.du.1N.Xn.w9.TF.ld.Rj.XH",
        vec![
            String::from("du"),
            String::from("1N"),
            String::from("Xn"),
            String::from("w9"),
            String::from("TF"),
            String::from("ld"),
            String::from("Rj"),
            String::from("XH"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_855() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "C3.Ql.CG.FV.v6",
        "C3.Ql.CG.FV.v6.6f.fG.DJ.bz.rP.ta.u5",
        vec![
            String::from("6f"),
            String::from("fG"),
            String::from("DJ"),
            String::from("bz"),
            String::from("rP"),
            String::from("ta"),
            String::from("u5"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_856() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "JQ.U9.ey.xb.tI.xg",
        "JQ.U9.ey.xb.tI.xg.6a.rg.1R.jF.yH.36",
        vec![
            String::from("6a"),
            String::from("rg"),
            String::from("1R"),
            String::from("jF"),
            String::from("yH"),
            String::from("36"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_857() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "sB.FF.Hb.RX.29.NO.uU",
        "sB.FF.Hb.RX.29.NO.uU.9z.MQ.si.7n.WR",
        vec![
            String::from("9z"),
            String::from("MQ"),
            String::from("si"),
            String::from("7n"),
            String::from("WR"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_858() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "mS.8H.G0.EW.GP.D7.iM.HI",
        "mS.8H.G0.EW.GP.D7.iM.HI.8r.rn.II.2S",
        vec![
            String::from("8r"),
            String::from("rn"),
            String::from("II"),
            String::from("2S"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_859() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "vH.bK.ct.m2.3U.PB.2w.0d.ZY",
        "vH.bK.ct.m2.3U.PB.2w.0d.ZY.ca.In.wN",
        vec![String::from("ca"), String::from("In"), String::from("wN")],
    );
}

#[test]
fn hiberella_auto_gen_test_860() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Be.Y3.YN.CG.mU.OL.rO.Wt.Ab.Bs",
        "Be.Y3.YN.CG.mU.OL.rO.Wt.Ab.Bs.7j.qT",
        vec![String::from("7j"), String::from("qT")],
    );
}

#[test]
fn hiberella_auto_gen_test_861() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "GD.Ku.cn.wN.Qn.qX.sd.9i.hd.h9.iz",
        "GD.Ku.cn.wN.Qn.qX.sd.9i.hd.h9.iz.xv",
        vec![String::from("xv")],
    );
}

#[test]
fn hiberella_auto_gen_test_862() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "CH",
        "CH.1c.27.10.sB.pd.Xu.5v.2A.6v.SD.lT.6N",
        vec![
            String::from("1c"),
            String::from("27"),
            String::from("10"),
            String::from("sB"),
            String::from("pd"),
            String::from("Xu"),
            String::from("5v"),
            String::from("2A"),
            String::from("6v"),
            String::from("SD"),
            String::from("lT"),
            String::from("6N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_863() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "uM.Nc",
        "uM.Nc.YG.ca.6U.Rx.NL.iy.hA.Xa.Oh.Lr.ZB",
        vec![
            String::from("YG"),
            String::from("ca"),
            String::from("6U"),
            String::from("Rx"),
            String::from("NL"),
            String::from("iy"),
            String::from("hA"),
            String::from("Xa"),
            String::from("Oh"),
            String::from("Lr"),
            String::from("ZB"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_864() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Li.tH.y7",
        "Li.tH.y7.yp.i8.2u.zu.5T.o6.0k.jS.YT.ra",
        vec![
            String::from("yp"),
            String::from("i8"),
            String::from("2u"),
            String::from("zu"),
            String::from("5T"),
            String::from("o6"),
            String::from("0k"),
            String::from("jS"),
            String::from("YT"),
            String::from("ra"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_865() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "HC.qp.8G.f9",
        "HC.qp.8G.f9.Zu.8W.RW.T3.uz.iU.Xv.KC.zc",
        vec![
            String::from("Zu"),
            String::from("8W"),
            String::from("RW"),
            String::from("T3"),
            String::from("uz"),
            String::from("iU"),
            String::from("Xv"),
            String::from("KC"),
            String::from("zc"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_866() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "AL.gh.Sk.6t.gN",
        "AL.gh.Sk.6t.gN.35.DD.ae.B0.4W.p3.ez.pT",
        vec![
            String::from("35"),
            String::from("DD"),
            String::from("ae"),
            String::from("B0"),
            String::from("4W"),
            String::from("p3"),
            String::from("ez"),
            String::from("pT"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_867() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "eu.NW.ES.5B.uI.wL",
        "eu.NW.ES.5B.uI.wL.B1.Wa.GM.ka.Cr.GW.la",
        vec![
            String::from("B1"),
            String::from("Wa"),
            String::from("GM"),
            String::from("ka"),
            String::from("Cr"),
            String::from("GW"),
            String::from("la"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_868() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "1x.L4.oI.kN.bh.WO.yz",
        "1x.L4.oI.kN.bh.WO.yz.A4.jl.00.Bg.kJ.KW",
        vec![
            String::from("A4"),
            String::from("jl"),
            String::from("00"),
            String::from("Bg"),
            String::from("kJ"),
            String::from("KW"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_869() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "iy.sQ.xH.s7.US.zK.de.r2",
        "iy.sQ.xH.s7.US.zK.de.r2.N6.6q.ai.fk.oK",
        vec![
            String::from("N6"),
            String::from("6q"),
            String::from("ai"),
            String::from("fk"),
            String::from("oK"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_870() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "l6.hK.rr.gq.Vp.gT.Om.Ex.UO",
        "l6.hK.rr.gq.Vp.gT.Om.Ex.UO.ON.Ow.Eh.Dd",
        vec![
            String::from("ON"),
            String::from("Ow"),
            String::from("Eh"),
            String::from("Dd"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_871() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "ND.14.5H.Eg.GK.ZA.wd.w2.U0.6o",
        "ND.14.5H.Eg.GK.ZA.wd.w2.U0.6o.iM.mq.qr",
        vec![String::from("iM"), String::from("mq"), String::from("qr")],
    );
}

#[test]
fn hiberella_auto_gen_test_872() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "oP.n9.iK.WQ.Ot.ex.00.Fy.I0.ZK.g9",
        "oP.n9.iK.WQ.Ot.ex.00.Fy.I0.ZK.g9.ev.LO",
        vec![String::from("ev"), String::from("LO")],
    );
}

#[test]
fn hiberella_auto_gen_test_873() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "9M.2K.O6.mq.oX.tX.Hf.DA.Hf.aM.io.7w",
        "9M.2K.O6.mq.oX.tX.Hf.DA.Hf.aM.io.7w.vs",
        vec![String::from("vs")],
    );
}

#[test]
fn hiberella_auto_gen_test_874() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Dl",
        "Dl.7l.83.S2.z1.rv.5b.2M.8l.W5.Ip.3G.W8.tz",
        vec![
            String::from("7l"),
            String::from("83"),
            String::from("S2"),
            String::from("z1"),
            String::from("rv"),
            String::from("5b"),
            String::from("2M"),
            String::from("8l"),
            String::from("W5"),
            String::from("Ip"),
            String::from("3G"),
            String::from("W8"),
            String::from("tz"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_875() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "3P.gI",
        "3P.gI.8Y.Ew.NI.C1.Le.GW.dy.O6.Hz.Gx.nr.qi",
        vec![
            String::from("8Y"),
            String::from("Ew"),
            String::from("NI"),
            String::from("C1"),
            String::from("Le"),
            String::from("GW"),
            String::from("dy"),
            String::from("O6"),
            String::from("Hz"),
            String::from("Gx"),
            String::from("nr"),
            String::from("qi"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_876() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "qp.TS.49",
        "qp.TS.49.zh.FH.L6.GI.4S.g1.eu.Gm.FD.w1.zR",
        vec![
            String::from("zh"),
            String::from("FH"),
            String::from("L6"),
            String::from("GI"),
            String::from("4S"),
            String::from("g1"),
            String::from("eu"),
            String::from("Gm"),
            String::from("FD"),
            String::from("w1"),
            String::from("zR"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_877() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Ua.5z.ni.bI",
        "Ua.5z.ni.bI.4n.IH.jX.Fm.Vt.gL.1a.km.4H.wr",
        vec![
            String::from("4n"),
            String::from("IH"),
            String::from("jX"),
            String::from("Fm"),
            String::from("Vt"),
            String::from("gL"),
            String::from("1a"),
            String::from("km"),
            String::from("4H"),
            String::from("wr"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_878() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "FK.92.wI.0b.xR",
        "FK.92.wI.0b.xR.aN.o0.DQ.ju.q8.eK.ur.oZ.iU",
        vec![
            String::from("aN"),
            String::from("o0"),
            String::from("DQ"),
            String::from("ju"),
            String::from("q8"),
            String::from("eK"),
            String::from("ur"),
            String::from("oZ"),
            String::from("iU"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_879() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "oJ.3w.YQ.oI.yP.Mz",
        "oJ.3w.YQ.oI.yP.Mz.mW.2m.QZ.Vl.RF.lg.7l.4I",
        vec![
            String::from("mW"),
            String::from("2m"),
            String::from("QZ"),
            String::from("Vl"),
            String::from("RF"),
            String::from("lg"),
            String::from("7l"),
            String::from("4I"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_880() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "wb.Be.W5.js.Ak.cV.EB",
        "wb.Be.W5.js.Ak.cV.EB.RU.Gf.gD.mM.o9.cH.mt",
        vec![
            String::from("RU"),
            String::from("Gf"),
            String::from("gD"),
            String::from("mM"),
            String::from("o9"),
            String::from("cH"),
            String::from("mt"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_881() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "H6.Gf.FB.v8.CZ.UU.AF.nR",
        "H6.Gf.FB.v8.CZ.UU.AF.nR.1b.Ep.3I.c4.qC.tw",
        vec![
            String::from("1b"),
            String::from("Ep"),
            String::from("3I"),
            String::from("c4"),
            String::from("qC"),
            String::from("tw"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_882() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "YE.A0.WX.pj.rk.IG.5j.5h.VN",
        "YE.A0.WX.pj.rk.IG.5j.5h.VN.NN.sJ.rv.Tj.fc",
        vec![
            String::from("NN"),
            String::from("sJ"),
            String::from("rv"),
            String::from("Tj"),
            String::from("fc"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_883() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "kb.5k.u4.s1.h2.gL.AE.U5.Uy.54",
        "kb.5k.u4.s1.h2.gL.AE.U5.Uy.54.1A.PJ.K9.ca",
        vec![
            String::from("1A"),
            String::from("PJ"),
            String::from("K9"),
            String::from("ca"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_884() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "6e.Fu.qy.si.dm.AV.PX.HC.XE.w4.Jl",
        "6e.Fu.qy.si.dm.AV.PX.HC.XE.w4.Jl.VV.S7.Sp",
        vec![String::from("VV"), String::from("S7"), String::from("Sp")],
    );
}

#[test]
fn hiberella_auto_gen_test_885() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "uh.nT.sm.hB.HA.k4.z6.du.t2.T9.7w.yP",
        "uh.nT.sm.hB.HA.k4.z6.du.t2.T9.7w.yP.td.IA",
        vec![String::from("td"), String::from("IA")],
    );
}

#[test]
fn hiberella_auto_gen_test_886() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "P6.Or.ma.lV.CC.Bi.w1.jD.13.14.xv.6P.h8",
        "P6.Or.ma.lV.CC.Bi.w1.jD.13.14.xv.6P.h8.Tw",
        vec![String::from("Tw")],
    );
}

#[test]
fn hiberella_auto_gen_test_887() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "nj",
        "nj.yf.5P.DF.GV.Tl.NL.8Z.l2.Tc.d3.cG.FV.L5.i5",
        vec![
            String::from("yf"),
            String::from("5P"),
            String::from("DF"),
            String::from("GV"),
            String::from("Tl"),
            String::from("NL"),
            String::from("8Z"),
            String::from("l2"),
            String::from("Tc"),
            String::from("d3"),
            String::from("cG"),
            String::from("FV"),
            String::from("L5"),
            String::from("i5"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_888() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Oq.Qf",
        "Oq.Qf.vt.W2.sa.q2.TK.Ct.ir.Sc.Tp.jX.iH.eX.BY",
        vec![
            String::from("vt"),
            String::from("W2"),
            String::from("sa"),
            String::from("q2"),
            String::from("TK"),
            String::from("Ct"),
            String::from("ir"),
            String::from("Sc"),
            String::from("Tp"),
            String::from("jX"),
            String::from("iH"),
            String::from("eX"),
            String::from("BY"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_889() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "q7.Er.gC",
        "q7.Er.gC.Gq.DQ.u1.js.oK.QT.wc.gi.NK.WW.Ss.6B",
        vec![
            String::from("Gq"),
            String::from("DQ"),
            String::from("u1"),
            String::from("js"),
            String::from("oK"),
            String::from("QT"),
            String::from("wc"),
            String::from("gi"),
            String::from("NK"),
            String::from("WW"),
            String::from("Ss"),
            String::from("6B"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_890() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "2h.4C.Rs.tO",
        "2h.4C.Rs.tO.36.PO.1w.tv.AQ.rA.3S.dQ.s0.WB.Ko",
        vec![
            String::from("36"),
            String::from("PO"),
            String::from("1w"),
            String::from("tv"),
            String::from("AQ"),
            String::from("rA"),
            String::from("3S"),
            String::from("dQ"),
            String::from("s0"),
            String::from("WB"),
            String::from("Ko"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_891() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "kq.LA.jQ.iw.fO",
        "kq.LA.jQ.iw.fO.78.qh.13.lk.JI.p8.gE.bT.U9.SA",
        vec![
            String::from("78"),
            String::from("qh"),
            String::from("13"),
            String::from("lk"),
            String::from("JI"),
            String::from("p8"),
            String::from("gE"),
            String::from("bT"),
            String::from("U9"),
            String::from("SA"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_892() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "04.Nw.BB.i1.a4.ZS",
        "04.Nw.BB.i1.a4.ZS.y6.4t.Ez.hO.LT.UD.MI.BJ.Sn",
        vec![
            String::from("y6"),
            String::from("4t"),
            String::from("Ez"),
            String::from("hO"),
            String::from("LT"),
            String::from("UD"),
            String::from("MI"),
            String::from("BJ"),
            String::from("Sn"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_893() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "oq.Xh.Q7.FX.GX.Od.lj",
        "oq.Xh.Q7.FX.GX.Od.lj.aO.Od.PG.DZ.Jb.YF.kP.qG",
        vec![
            String::from("aO"),
            String::from("Od"),
            String::from("PG"),
            String::from("DZ"),
            String::from("Jb"),
            String::from("YF"),
            String::from("kP"),
            String::from("qG"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_894() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "YV.h1.u1.vy.mi.3s.u6.W6",
        "YV.h1.u1.vy.mi.3s.u6.W6.iI.wN.BO.oF.5C.xe.UU",
        vec![
            String::from("iI"),
            String::from("wN"),
            String::from("BO"),
            String::from("oF"),
            String::from("5C"),
            String::from("xe"),
            String::from("UU"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_895() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "sj.aM.TW.UN.E0.ON.w2.OR.2G",
        "sj.aM.TW.UN.E0.ON.w2.OR.2G.Al.mK.9U.a1.5H.87",
        vec![
            String::from("Al"),
            String::from("mK"),
            String::from("9U"),
            String::from("a1"),
            String::from("5H"),
            String::from("87"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_896() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "H0.vG.cy.CU.wo.VK.eW.rU.P5.NI",
        "H0.vG.cy.CU.wo.VK.eW.rU.P5.NI.IB.Gl.Dj.YN.0A",
        vec![
            String::from("IB"),
            String::from("Gl"),
            String::from("Dj"),
            String::from("YN"),
            String::from("0A"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_897() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "uh.0u.j6.BW.t3.ei.Ua.h8.8v.LZ.UX",
        "uh.0u.j6.BW.t3.ei.Ua.h8.8v.LZ.UX.r4.Vc.qb.sf",
        vec![
            String::from("r4"),
            String::from("Vc"),
            String::from("qb"),
            String::from("sf"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_898() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "yw.8o.Cl.er.2a.aq.da.6J.0U.jP.cF.Y2",
        "yw.8o.Cl.er.2a.aq.da.6J.0U.jP.cF.Y2.7y.iB.j8",
        vec![String::from("7y"), String::from("iB"), String::from("j8")],
    );
}

#[test]
fn hiberella_auto_gen_test_899() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "TJ.9B.cP.6h.Fd.2X.zJ.oM.78.4t.xC.6V.HL",
        "TJ.9B.cP.6h.Fd.2X.zJ.oM.78.4t.xC.6V.HL.Of.B5",
        vec![String::from("Of"), String::from("B5")],
    );
}

#[test]
fn hiberella_auto_gen_test_900() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "gE.hi.TC.yS.SJ.dE.sn.Y8.1l.pZ.37.cV.Dw.8n",
        "gE.hi.TC.yS.SJ.dE.sn.Y8.1l.pZ.37.cV.Dw.8n.78",
        vec![String::from("78")],
    );
}
