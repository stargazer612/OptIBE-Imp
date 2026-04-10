mod common;
pub use common::*;

use ibe_schemes::standard::unbounded_hibe::UnboundedHIBE;

#[test]
fn unbounded_hibe_auto_gen_test_1() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "Gu", "Gu");
}

#[test]
fn unbounded_hibe_auto_gen_test_2() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "mU", "mU.et");
}

#[test]
fn unbounded_hibe_auto_gen_test_3() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "KL.pI", "KL.pI");
}

#[test]
fn unbounded_hibe_auto_gen_test_4() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "K6", "K6.IM.na.On.oq");
}

#[test]
fn unbounded_hibe_auto_gen_test_5() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "M0.7V", "M0.7V.sV.ht.wj");
}

#[test]
fn unbounded_hibe_auto_gen_test_6() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "AI.eJ.Tz", "AI.eJ.Tz.kz.8s");
}

#[test]
fn unbounded_hibe_auto_gen_test_7() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "wy.mz.0B.pJ", "wy.mz.0B.pJ.Jz");
}

#[test]
fn unbounded_hibe_auto_gen_test_8() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "ui.po.RQ.X9.3M", "ui.po.RQ.X9.3M");
}

#[test]
fn unbounded_hibe_auto_gen_test_9() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "s4", "s4.HR.BV.4x.OA.ms.3E.he");
}

#[test]
fn unbounded_hibe_auto_gen_test_10() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "7R.Fv", "7R.Fv.r2.Df.fO.w9.hv.Wk");
}

#[test]
fn unbounded_hibe_auto_gen_test_11() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "KY.7f.26.3U", "KY.7f.26.3U.Um.6O.Vl.1V");
}

#[test]
fn unbounded_hibe_auto_gen_test_12() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "5l.WY.br.zO.83.Lb", "5l.WY.br.zO.83.Lb.dV.M8");
}

#[test]
fn unbounded_hibe_auto_gen_test_13() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "3l.Gn.5w.C5.ep.bv.7P", "3l.Gn.5w.C5.ep.bv.7P.IS");
}

#[test]
fn unbounded_hibe_auto_gen_test_14() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "e0.u2.Ox.Wm.qp.Uj.y5.hl", "e0.u2.Ox.Wm.qp.Uj.y5.hl");
}

#[test]
fn unbounded_hibe_auto_gen_test_15() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "aj", "aj.VZ.y7.bi.IQ.xX.eX.uw.ZL.UC");
}

#[test]
fn unbounded_hibe_auto_gen_test_16() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "Hl.XI", "Hl.XI.Eg.Mt.ah.Rf.ki.2Q.dZ.ll");
}

#[test]
fn unbounded_hibe_auto_gen_test_17() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "wH.oh.WB.MI.fI", "wH.oh.WB.MI.fI.5P.bo.3x.VA.yx");
}

#[test]
fn unbounded_hibe_auto_gen_test_18() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "g4.rw.Sf.ir.V9.CU.0Z",
        "g4.rw.Sf.ir.V9.CU.0Z.H0.na.6I",
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_19() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "GM.mA.1r.my.G3.CX.6w.V5",
        "GM.mA.1r.my.G3.CX.6w.V5.xq.bm",
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_20() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "Pm.3t.aH.xa.6e.CW.3I.Kz.kn",
        "Pm.3t.aH.xa.6e.CW.3I.Kz.kn.Ie",
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_21() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "Q8.A3.xy.3v.bX.Ts.lZ.zC.z7.KL",
        "Q8.A3.xy.3v.bX.Ts.lZ.zC.z7.KL",
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_22() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "c1", "c1");
}

#[test]
fn unbounded_hibe_auto_gen_test_23() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "sN", "sN.66");
}

#[test]
fn unbounded_hibe_auto_gen_test_24() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "KV.J8", "KV.J8");
}

#[test]
fn unbounded_hibe_auto_gen_test_25() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "A0", "A0.WT.HU.bv.Aw");
}

#[test]
fn unbounded_hibe_auto_gen_test_26() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "eJ.e2", "eJ.e2.mK.Gu.Sg");
}

#[test]
fn unbounded_hibe_auto_gen_test_27() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "K7.1V.5H", "K7.1V.5H.Pi.WJ");
}

#[test]
fn unbounded_hibe_auto_gen_test_28() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "1G.6e.kB.fl", "1G.6e.kB.fl.FW");
}

#[test]
fn unbounded_hibe_auto_gen_test_29() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "jk.Qy.Hw.7F.k2", "jk.Qy.Hw.7F.k2");
}

#[test]
fn unbounded_hibe_auto_gen_test_30() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "R5", "R5.8B.pK.nW.f3.fX.dG.vm");
}

#[test]
fn unbounded_hibe_auto_gen_test_31() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "eP.cY", "eP.cY.SR.va.Ek.Ji.V4.uV");
}

#[test]
fn unbounded_hibe_auto_gen_test_32() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "X7.tw.Uq.hx", "X7.tw.Uq.hx.1c.Qv.8I.au");
}

#[test]
fn unbounded_hibe_auto_gen_test_33() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "fo.xc.Fc.tb.rb.bB", "fo.xc.Fc.tb.rb.bB.0Q.57");
}

#[test]
fn unbounded_hibe_auto_gen_test_34() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "oz.sB.od.SQ.QE.dt.tf", "oz.sB.od.SQ.QE.dt.tf.um");
}

#[test]
fn unbounded_hibe_auto_gen_test_35() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "PD.oC.k2.Ys.bE.BJ.on.7U", "PD.oC.k2.Ys.bE.BJ.on.7U");
}

#[test]
fn unbounded_hibe_auto_gen_test_36() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "Ih", "Ih.tC.HW.nT.Jl.l2.Iy.kE.8d.n3");
}

#[test]
fn unbounded_hibe_auto_gen_test_37() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "jy.Ro", "jy.Ro.97.6P.if.Ek.bn.qm.40.Hf");
}

#[test]
fn unbounded_hibe_auto_gen_test_38() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "Sb.Lu.He.QY.G1", "Sb.Lu.He.QY.G1.8A.QD.4i.nu.Bz");
}

#[test]
fn unbounded_hibe_auto_gen_test_39() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "Rm.fI.8U.gq.Ps.T7.eA",
        "Rm.fI.8U.gq.Ps.T7.eA.tY.Kl.Qg",
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_40() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "EI.BR.f4.BB.ji.GD.ZF.DH",
        "EI.BR.f4.BB.ji.GD.ZF.DH.Qm.qc",
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_41() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "i2.N4.s6.v9.BZ.0z.QO.3F.l6",
        "i2.N4.s6.v9.BZ.0z.QO.3F.l6.45",
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_42() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "Tq.2a.Qt.Q6.dV.TB.9F.Is.VM.ls",
        "Tq.2a.Qt.Q6.dV.TB.9F.Is.VM.ls",
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_43() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "sp", "sp");
}

#[test]
fn unbounded_hibe_auto_gen_test_44() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "H9", "H9.eC");
}

#[test]
fn unbounded_hibe_auto_gen_test_45() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "ZW.O3", "ZW.O3");
}

#[test]
fn unbounded_hibe_auto_gen_test_46() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "BS", "BS.KA.3R.RQ.Bl");
}

#[test]
fn unbounded_hibe_auto_gen_test_47() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "oq.zE", "oq.zE.Ry.vu.4T");
}

#[test]
fn unbounded_hibe_auto_gen_test_48() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "TL.ZC.PD", "TL.ZC.PD.u4.re");
}

#[test]
fn unbounded_hibe_auto_gen_test_49() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "lR.C4.Eh.61", "lR.C4.Eh.61.Sl");
}

#[test]
fn unbounded_hibe_auto_gen_test_50() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "xM.Ll.pZ.i5.LV", "xM.Ll.pZ.i5.LV");
}

#[test]
fn unbounded_hibe_auto_gen_test_51() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "j8", "j8.ny.XZ.ym.VE.HY.XS.uz");
}

#[test]
fn unbounded_hibe_auto_gen_test_52() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "EY.A6", "EY.A6.bL.rY.wW.Js.l1.Hf");
}

#[test]
fn unbounded_hibe_auto_gen_test_53() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "Y9.mv.DU.IR", "Y9.mv.DU.IR.e6.ju.MU.2W");
}

#[test]
fn unbounded_hibe_auto_gen_test_54() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "Vw.fG.R7.X2.4W.op", "Vw.fG.R7.X2.4W.op.W6.7j");
}

#[test]
fn unbounded_hibe_auto_gen_test_55() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "f6.wa.Ed.ER.tz.LM.1e", "f6.wa.Ed.ER.tz.LM.1e.M8");
}

#[test]
fn unbounded_hibe_auto_gen_test_56() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "eW.l5.vS.M4.z9.H8.J3.j9", "eW.l5.vS.M4.z9.H8.J3.j9");
}

#[test]
fn unbounded_hibe_auto_gen_test_57() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "6y", "6y.mo.vJ.wW.En.1N.QJ.aP.Dr.9M");
}

#[test]
fn unbounded_hibe_auto_gen_test_58() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "MK.rF", "MK.rF.H7.Kg.sX.Wp.F0.mX.bA.ma");
}

#[test]
fn unbounded_hibe_auto_gen_test_59() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "2w.XG.Pt.ue.UT", "2w.XG.Pt.ue.UT.2j.8O.MI.P0.UI");
}

#[test]
fn unbounded_hibe_auto_gen_test_60() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "it.su.BE.Iw.Yd.5W.sp",
        "it.su.BE.Iw.Yd.5W.sp.zJ.hC.CJ",
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_61() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "FY.2R.Sb.E4.Af.fo.yn.D9",
        "FY.2R.Sb.E4.Af.fo.yn.D9.Jl.Dv",
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_62() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "FO.u9.lA.qC.Iw.Bt.K8.3Z.jA",
        "FO.u9.lA.qC.Iw.Bt.K8.3Z.jA.Y9",
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_63() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "rh.Xv.sm.M8.Wa.Sk.dD.c6.My.J4",
        "rh.Xv.sm.M8.Wa.Sk.dD.c6.My.J4",
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_64() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "s0", "s0");
}

#[test]
fn unbounded_hibe_auto_gen_test_65() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "vt", "vt.3z");
}

#[test]
fn unbounded_hibe_auto_gen_test_66() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "Hx.gE", "Hx.gE");
}

#[test]
fn unbounded_hibe_auto_gen_test_67() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "ib", "ib.wt.qW.sC.dl");
}

#[test]
fn unbounded_hibe_auto_gen_test_68() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "XH.p0", "XH.p0.MZ.xD.Fo");
}

#[test]
fn unbounded_hibe_auto_gen_test_69() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "hX.7o.Qc", "hX.7o.Qc.jy.hQ");
}

#[test]
fn unbounded_hibe_auto_gen_test_70() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "QN.GM.9K.Gd", "QN.GM.9K.Gd.7d");
}

#[test]
fn unbounded_hibe_auto_gen_test_71() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "ng.Qg.CZ.Bk.E2", "ng.Qg.CZ.Bk.E2");
}

#[test]
fn unbounded_hibe_auto_gen_test_72() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "Lc", "Lc.pg.wo.1L.5g.bf.lH.W2");
}

#[test]
fn unbounded_hibe_auto_gen_test_73() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "sq.qD", "sq.qD.gR.9V.HV.ID.P7.MC");
}

#[test]
fn unbounded_hibe_auto_gen_test_74() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "e0.ly.fh.pg", "e0.ly.fh.pg.wq.Ba.5Q.Ve");
}

#[test]
fn unbounded_hibe_auto_gen_test_75() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "rz.hm.N7.nA.dO.li", "rz.hm.N7.nA.dO.li.Om.tf");
}

#[test]
fn unbounded_hibe_auto_gen_test_76() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "PM.lI.Oc.u5.ed.5Z.xI", "PM.lI.Oc.u5.ed.5Z.xI.g8");
}

#[test]
fn unbounded_hibe_auto_gen_test_77() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "cC.fU.9h.hF.vf.Rx.fj.Hr", "cC.fU.9h.hF.vf.Rx.fj.Hr");
}

#[test]
fn unbounded_hibe_auto_gen_test_78() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "VC", "VC.AG.4E.na.tX.bm.ZD.9O.cu.RG");
}

#[test]
fn unbounded_hibe_auto_gen_test_79() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "3h.N5", "3h.N5.R3.Ws.LX.ul.yL.KS.Cm.yu");
}

#[test]
fn unbounded_hibe_auto_gen_test_80() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "ek.95.0h.iZ.rk", "ek.95.0h.iZ.rk.ZN.rl.yA.Ha.aQ");
}

#[test]
fn unbounded_hibe_auto_gen_test_81() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "1N.RF.av.F2.01.7W.rg",
        "1N.RF.av.F2.01.7W.rg.re.5C.tc",
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_82() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "Zy.hE.Rc.ae.jV.Bv.NJ.lS",
        "Zy.hE.Rc.ae.jV.Bv.NJ.lS.iS.oQ",
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_83() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "w2.Qz.F8.kn.zE.xB.QK.WZ.hC",
        "w2.Qz.F8.kn.zE.xB.QK.WZ.hC.sN",
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_84() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "v1.bU.p3.FX.re.c6.hr.jZ.Me.Rn",
        "v1.bU.p3.FX.re.c6.hr.jZ.Me.Rn",
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_85() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "DY", "DY");
}

#[test]
fn unbounded_hibe_auto_gen_test_86() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "NX", "NX.xO");
}

#[test]
fn unbounded_hibe_auto_gen_test_87() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "Jz.FG", "Jz.FG");
}

#[test]
fn unbounded_hibe_auto_gen_test_88() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "pE", "pE.kh.xT.SS.q5");
}

#[test]
fn unbounded_hibe_auto_gen_test_89() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "0A.I3", "0A.I3.Gr.Dv.0q");
}

#[test]
fn unbounded_hibe_auto_gen_test_90() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "Uy.iz.sa", "Uy.iz.sa.Jz.pr");
}

#[test]
fn unbounded_hibe_auto_gen_test_91() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "fD.QP.bv.P2", "fD.QP.bv.P2.ZK");
}

#[test]
fn unbounded_hibe_auto_gen_test_92() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "zI.5x.3n.DN.Da", "zI.5x.3n.DN.Da");
}

#[test]
fn unbounded_hibe_auto_gen_test_93() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "Hy", "Hy.io.jw.jz.3S.Sh.L6.jc");
}

#[test]
fn unbounded_hibe_auto_gen_test_94() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "mD.r8", "mD.r8.nD.IK.Wl.Nj.zj.VC");
}

#[test]
fn unbounded_hibe_auto_gen_test_95() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "K8.aI.bm.Ik", "K8.aI.bm.Ik.ZU.dC.Or.n6");
}

#[test]
fn unbounded_hibe_auto_gen_test_96() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "IM.54.KB.3g.Kp.0J", "IM.54.KB.3g.Kp.0J.qy.1u");
}

#[test]
fn unbounded_hibe_auto_gen_test_97() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "7t.79.DN.9L.Sk.i8.tZ", "7t.79.DN.9L.Sk.i8.tZ.cj");
}

#[test]
fn unbounded_hibe_auto_gen_test_98() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "fG.vY.XM.Gg.pT.qI.xl.na", "fG.vY.XM.Gg.pT.qI.xl.na");
}

#[test]
fn unbounded_hibe_auto_gen_test_99() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "mS", "mS.O9.2d.AX.RH.FW.vt.fC.3E.GF");
}

#[test]
fn unbounded_hibe_auto_gen_test_100() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "dz.3d", "dz.3d.Vg.cZ.jA.mB.F8.4f.HK.vZ");
}

#[test]
fn unbounded_hibe_auto_gen_test_101() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "Ct.Pn.Qh.8U.0x", "Ct.Pn.Qh.8U.0x.Xc.FT.Zo.QL.y0");
}

#[test]
fn unbounded_hibe_auto_gen_test_102() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "ts.P7.c9.cx.tx.Ch.oy",
        "ts.P7.c9.cx.tx.Ch.oy.6A.EM.no",
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_103() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "Mt.9q.gy.dM.Sk.X5.Zd.lb",
        "Mt.9q.gy.dM.Sk.X5.Zd.lb.8s.0w",
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_104() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "3L.m4.wU.eg.5e.XV.WO.Nz.fj",
        "3L.m4.wU.eg.5e.XV.WO.Nz.fj.vk",
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_105() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "BP.Ug.Bg.X2.EU.Ir.kz.3W.N8.5E",
        "BP.Ug.Bg.X2.EU.Ir.kz.3W.N8.5E",
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_106() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "fq", "fq");
}

#[test]
fn unbounded_hibe_auto_gen_test_107() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "8d", "8d.23");
}

#[test]
fn unbounded_hibe_auto_gen_test_108() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "yU.4k", "yU.4k");
}

#[test]
fn unbounded_hibe_auto_gen_test_109() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "3L", "3L.ic.KG.Zu.5S");
}

#[test]
fn unbounded_hibe_auto_gen_test_110() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "BB.rF", "BB.rF.jV.cs.EI");
}

#[test]
fn unbounded_hibe_auto_gen_test_111() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "vf.vE.3k", "vf.vE.3k.Q5.ne");
}

#[test]
fn unbounded_hibe_auto_gen_test_112() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "1M.pj.OT.CY", "1M.pj.OT.CY.gi");
}

#[test]
fn unbounded_hibe_auto_gen_test_113() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "cB.Ew.YY.uS.7w", "cB.Ew.YY.uS.7w");
}

#[test]
fn unbounded_hibe_auto_gen_test_114() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "ea", "ea.tx.7c.mk.5t.lN.pr.M4");
}

#[test]
fn unbounded_hibe_auto_gen_test_115() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "3w.I4", "3w.I4.Ug.NJ.mf.Q0.jd.NY");
}

#[test]
fn unbounded_hibe_auto_gen_test_116() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "lz.Pt.qf.OO", "lz.Pt.qf.OO.pT.nr.dy.zd");
}

#[test]
fn unbounded_hibe_auto_gen_test_117() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "cY.yl.Rw.ug.Y9.N4", "cY.yl.Rw.ug.Y9.N4.q8.ID");
}

#[test]
fn unbounded_hibe_auto_gen_test_118() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "S4.nI.aM.Gj.iF.tR.rX", "S4.nI.aM.Gj.iF.tR.rX.9n");
}

#[test]
fn unbounded_hibe_auto_gen_test_119() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "Rz.xs.oa.nv.yF.jT.gE.9i", "Rz.xs.oa.nv.yF.jT.gE.9i");
}

#[test]
fn unbounded_hibe_auto_gen_test_120() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "cP", "cP.7R.qw.5R.0G.L1.Qp.Vi.dY.Eo");
}

#[test]
fn unbounded_hibe_auto_gen_test_121() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "97.dI", "97.dI.bF.p3.zi.oG.9b.5L.Hn.Nt");
}

#[test]
fn unbounded_hibe_auto_gen_test_122() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(scheme, "wT.l2.Uk.77.ev", "wT.l2.Uk.77.ev.bl.Fr.TV.Xy.na");
}

#[test]
fn unbounded_hibe_auto_gen_test_123() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "1e.mC.zK.1L.VL.5c.ZR",
        "1e.mC.zK.1L.VL.5c.ZR.zW.om.Gv",
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_124() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "6f.hA.zr.Xo.0I.ld.oM.Q3",
        "6f.hA.zr.Xo.0I.ld.oM.Q3.ck.bv",
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_125() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "AP.LT.Kf.53.RJ.ZT.xp.Bz.oE",
        "AP.LT.Kf.53.RJ.ZT.xp.Bz.oE.46",
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_126() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "st.FX.ry.aV.5C.wL.e3.gz.lY.MX",
        "st.FX.ry.aV.5C.wL.e3.gz.lY.MX",
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_127() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(scheme, "fH", "fH.8G", vec![String::from("8G")]);
}

#[test]
fn unbounded_hibe_auto_gen_test_128() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "SK",
        "SK.1Z.7d.v1.AH",
        vec![
            String::from("1Z"),
            String::from("7d"),
            String::from("v1"),
            String::from("AH"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_129() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "tp.C7",
        "tp.C7.VK.Ih.ej",
        vec![String::from("VK"), String::from("Ih"), String::from("ej")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_130() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "T7.RS.M0",
        "T7.RS.M0.Up.Xu",
        vec![String::from("Up"), String::from("Xu")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_131() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "x2.bQ.5S.rd",
        "x2.bQ.5S.rd.uQ",
        vec![String::from("uQ")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_132() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "GA",
        "GA.Jl.LB.Jn.Mq.VG.2z.NR",
        vec![
            String::from("Jl"),
            String::from("LB"),
            String::from("Jn"),
            String::from("Mq"),
            String::from("VG"),
            String::from("2z"),
            String::from("NR"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_133() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "B3.CE",
        "B3.CE.6i.6V.Th.SD.Cb.hP",
        vec![
            String::from("6i"),
            String::from("6V"),
            String::from("Th"),
            String::from("SD"),
            String::from("Cb"),
            String::from("hP"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_134() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "Bo.Fi.uU.zk",
        "Bo.Fi.uU.zk.ky.Pl.R5.QU",
        vec![
            String::from("ky"),
            String::from("Pl"),
            String::from("R5"),
            String::from("QU"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_135() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "nI.l4.OM.Fe.1N.bZ",
        "nI.l4.OM.Fe.1N.bZ.zQ.oc",
        vec![String::from("zQ"), String::from("oc")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_136() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "Mp.kZ.pR.iz.Io.4D.pD",
        "Mp.kZ.pR.iz.Io.4D.pD.AQ",
        vec![String::from("AQ")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_137() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "ZW",
        "ZW.wa.Dx.Hc.XL.Bj.7G.Gg.F5.sL",
        vec![
            String::from("wa"),
            String::from("Dx"),
            String::from("Hc"),
            String::from("XL"),
            String::from("Bj"),
            String::from("7G"),
            String::from("Gg"),
            String::from("F5"),
            String::from("sL"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_138() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "e4.3n",
        "e4.3n.F0.Sk.Wv.0W.pc.vR.Ov.RI",
        vec![
            String::from("F0"),
            String::from("Sk"),
            String::from("Wv"),
            String::from("0W"),
            String::from("pc"),
            String::from("vR"),
            String::from("Ov"),
            String::from("RI"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_139() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "eU.Du.yc.qd.1m",
        "eU.Du.yc.qd.1m.Ej.bn.as.9M.f4",
        vec![
            String::from("Ej"),
            String::from("bn"),
            String::from("as"),
            String::from("9M"),
            String::from("f4"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_140() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "0L.QG.Gp.6O.s3.MU.fw",
        "0L.QG.Gp.6O.s3.MU.fw.xx.3r.K4",
        vec![String::from("xx"), String::from("3r"), String::from("K4")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_141() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "Sm.kf.sc.kK.B9.He.FV.HR",
        "Sm.kf.sc.kK.B9.He.FV.HR.em.oc",
        vec![String::from("em"), String::from("oc")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_142() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "Mg.g9.rq.Mc.oe.zL.zv.Wo.Vu",
        "Mg.g9.rq.Mc.oe.zL.zv.Wo.Vu.SN",
        vec![String::from("SN")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_143() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(scheme, "oV", "oV.0m", vec![String::from("0m")]);
}

#[test]
fn unbounded_hibe_auto_gen_test_144() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "mQ",
        "mQ.4z.0G.QS.3A",
        vec![
            String::from("4z"),
            String::from("0G"),
            String::from("QS"),
            String::from("3A"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_145() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "gD.Nx",
        "gD.Nx.xA.Ap.iT",
        vec![String::from("xA"), String::from("Ap"), String::from("iT")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_146() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "Wn.p1.D9",
        "Wn.p1.D9.Me.zR",
        vec![String::from("Me"), String::from("zR")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_147() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "Q2.7e.Yy.Cu",
        "Q2.7e.Yy.Cu.D6",
        vec![String::from("D6")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_148() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "Zz",
        "Zz.he.XE.9D.8J.xq.IB.td",
        vec![
            String::from("he"),
            String::from("XE"),
            String::from("9D"),
            String::from("8J"),
            String::from("xq"),
            String::from("IB"),
            String::from("td"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_149() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "6s.OF",
        "6s.OF.ZX.fZ.hI.PX.4Z.5s",
        vec![
            String::from("ZX"),
            String::from("fZ"),
            String::from("hI"),
            String::from("PX"),
            String::from("4Z"),
            String::from("5s"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_150() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "gF.hG.UH.tU",
        "gF.hG.UH.tU.st.d5.cf.UU",
        vec![
            String::from("st"),
            String::from("d5"),
            String::from("cf"),
            String::from("UU"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_151() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "M7.yX.0e.Iv.4D.Sl",
        "M7.yX.0e.Iv.4D.Sl.Rs.Pm",
        vec![String::from("Rs"), String::from("Pm")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_152() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "yC.kd.xV.5v.PL.ot.nA",
        "yC.kd.xV.5v.PL.ot.nA.8D",
        vec![String::from("8D")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_153() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "iS",
        "iS.XM.4t.N7.kb.Qs.nJ.bj.NK.hl",
        vec![
            String::from("XM"),
            String::from("4t"),
            String::from("N7"),
            String::from("kb"),
            String::from("Qs"),
            String::from("nJ"),
            String::from("bj"),
            String::from("NK"),
            String::from("hl"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_154() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "4u.Dq",
        "4u.Dq.iO.pu.ty.5k.Hu.Wb.B4.7x",
        vec![
            String::from("iO"),
            String::from("pu"),
            String::from("ty"),
            String::from("5k"),
            String::from("Hu"),
            String::from("Wb"),
            String::from("B4"),
            String::from("7x"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_155() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "zF.ld.Cw.QX.2C",
        "zF.ld.Cw.QX.2C.jx.9U.xQ.mQ.JA",
        vec![
            String::from("jx"),
            String::from("9U"),
            String::from("xQ"),
            String::from("mQ"),
            String::from("JA"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_156() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "nm.uS.n4.SB.ow.Kl.ot",
        "nm.uS.n4.SB.ow.Kl.ot.28.cS.Nz",
        vec![String::from("28"), String::from("cS"), String::from("Nz")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_157() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "Fi.vw.74.S4.sU.wX.1o.d8",
        "Fi.vw.74.S4.sU.wX.1o.d8.8i.aF",
        vec![String::from("8i"), String::from("aF")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_158() {
    let k = 1;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "Mz.Uh.qo.sG.cq.IH.eJ.h3.IQ",
        "Mz.Uh.qo.sG.cq.IH.eJ.h3.IQ.S3",
        vec![String::from("S3")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_159() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(scheme, "ye", "ye.AE", vec![String::from("AE")]);
}

#[test]
fn unbounded_hibe_auto_gen_test_160() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "Fb",
        "Fb.kK.Jg.C5.7d",
        vec![
            String::from("kK"),
            String::from("Jg"),
            String::from("C5"),
            String::from("7d"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_161() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "zx.GL",
        "zx.GL.Ro.c6.iI",
        vec![String::from("Ro"), String::from("c6"), String::from("iI")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_162() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "cr.Dq.PI",
        "cr.Dq.PI.J3.FH",
        vec![String::from("J3"), String::from("FH")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_163() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "Oe.tn.Qu.xG",
        "Oe.tn.Qu.xG.V0",
        vec![String::from("V0")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_164() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "sf",
        "sf.UC.23.oC.M8.gi.b8.4V",
        vec![
            String::from("UC"),
            String::from("23"),
            String::from("oC"),
            String::from("M8"),
            String::from("gi"),
            String::from("b8"),
            String::from("4V"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_165() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "KY.sf",
        "KY.sf.LQ.Yf.HA.48.k3.na",
        vec![
            String::from("LQ"),
            String::from("Yf"),
            String::from("HA"),
            String::from("48"),
            String::from("k3"),
            String::from("na"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_166() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "S3.Rt.HM.tM",
        "S3.Rt.HM.tM.7d.Kb.ft.QV",
        vec![
            String::from("7d"),
            String::from("Kb"),
            String::from("ft"),
            String::from("QV"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_167() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "Aj.dT.zv.Bw.uy.qE",
        "Aj.dT.zv.Bw.uy.qE.kM.My",
        vec![String::from("kM"), String::from("My")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_168() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "xU.hI.Zp.GY.QE.FS.cJ",
        "xU.hI.Zp.GY.QE.FS.cJ.GO",
        vec![String::from("GO")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_169() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "G4",
        "G4.un.yH.Sv.rk.vD.Xw.np.Ut.my",
        vec![
            String::from("un"),
            String::from("yH"),
            String::from("Sv"),
            String::from("rk"),
            String::from("vD"),
            String::from("Xw"),
            String::from("np"),
            String::from("Ut"),
            String::from("my"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_170() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "dz.Xo",
        "dz.Xo.VA.dS.i2.NX.3Y.vk.VJ.N4",
        vec![
            String::from("VA"),
            String::from("dS"),
            String::from("i2"),
            String::from("NX"),
            String::from("3Y"),
            String::from("vk"),
            String::from("VJ"),
            String::from("N4"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_171() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "4G.5S.0Y.mk.VT",
        "4G.5S.0Y.mk.VT.kK.fQ.sn.oH.Ek",
        vec![
            String::from("kK"),
            String::from("fQ"),
            String::from("sn"),
            String::from("oH"),
            String::from("Ek"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_172() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "Nm.y6.6u.pZ.Hq.VD.rH",
        "Nm.y6.6u.pZ.Hq.VD.rH.Fc.Nv.bz",
        vec![String::from("Fc"), String::from("Nv"), String::from("bz")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_173() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "FT.xx.iJ.WG.Ha.DE.rj.QA",
        "FT.xx.iJ.WG.Ha.DE.rj.QA.m8.F6",
        vec![String::from("m8"), String::from("F6")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_174() {
    let k = 1;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "bt.xW.ts.AJ.gP.cp.4x.Mc.8U",
        "bt.xW.ts.AJ.gP.cp.4x.Mc.8U.KC",
        vec![String::from("KC")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_175() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(scheme, "jm", "jm.RX", vec![String::from("RX")]);
}

#[test]
fn unbounded_hibe_auto_gen_test_176() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "rt",
        "rt.mn.Yn.pQ.Rz",
        vec![
            String::from("mn"),
            String::from("Yn"),
            String::from("pQ"),
            String::from("Rz"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_177() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "Gx.R3",
        "Gx.R3.9N.3T.IW",
        vec![String::from("9N"), String::from("3T"), String::from("IW")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_178() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "zo.na.yI",
        "zo.na.yI.Ga.p2",
        vec![String::from("Ga"), String::from("p2")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_179() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "il.rr.HO.Ip",
        "il.rr.HO.Ip.gC",
        vec![String::from("gC")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_180() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "PK",
        "PK.Ns.LX.fI.AI.M2.0u.hG",
        vec![
            String::from("Ns"),
            String::from("LX"),
            String::from("fI"),
            String::from("AI"),
            String::from("M2"),
            String::from("0u"),
            String::from("hG"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_181() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "PA.GD",
        "PA.GD.XT.H1.hm.Bh.cd.ar",
        vec![
            String::from("XT"),
            String::from("H1"),
            String::from("hm"),
            String::from("Bh"),
            String::from("cd"),
            String::from("ar"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_182() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "iy.7N.Z6.2N",
        "iy.7N.Z6.2N.fz.Ks.c7.b9",
        vec![
            String::from("fz"),
            String::from("Ks"),
            String::from("c7"),
            String::from("b9"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_183() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "4U.It.ES.by.XI.PO",
        "4U.It.ES.by.XI.PO.QZ.6r",
        vec![String::from("QZ"), String::from("6r")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_184() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "4i.cq.rg.JM.Hu.Pc.lv",
        "4i.cq.rg.JM.Hu.Pc.lv.GM",
        vec![String::from("GM")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_185() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "s8",
        "s8.pV.uf.NV.Ea.Cb.yB.D3.96.KJ",
        vec![
            String::from("pV"),
            String::from("uf"),
            String::from("NV"),
            String::from("Ea"),
            String::from("Cb"),
            String::from("yB"),
            String::from("D3"),
            String::from("96"),
            String::from("KJ"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_186() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "Az.ea",
        "Az.ea.GX.yK.z8.Fc.Xp.Br.ph.bI",
        vec![
            String::from("GX"),
            String::from("yK"),
            String::from("z8"),
            String::from("Fc"),
            String::from("Xp"),
            String::from("Br"),
            String::from("ph"),
            String::from("bI"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_187() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "R4.Kk.DZ.bp.PR",
        "R4.Kk.DZ.bp.PR.0w.7G.sN.oT.eF",
        vec![
            String::from("0w"),
            String::from("7G"),
            String::from("sN"),
            String::from("oT"),
            String::from("eF"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_188() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "b2.Yv.bG.FD.BI.uY.bP",
        "b2.Yv.bG.FD.BI.uY.bP.0i.5y.Dm",
        vec![String::from("0i"), String::from("5y"), String::from("Dm")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_189() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "so.ot.vq.nt.RU.Hb.Op.wg",
        "so.ot.vq.nt.RU.Hb.Op.wg.1M.34",
        vec![String::from("1M"), String::from("34")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_190() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "eX.Qy.OH.po.ur.vK.Vx.52.8x",
        "eX.Qy.OH.po.ur.vK.Vx.52.8x.uP",
        vec![String::from("uP")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_191() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(scheme, "Sb", "Sb.aR", vec![String::from("aR")]);
}

#[test]
fn unbounded_hibe_auto_gen_test_192() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "VK",
        "VK.9G.Z0.9f.GI",
        vec![
            String::from("9G"),
            String::from("Z0"),
            String::from("9f"),
            String::from("GI"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_193() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "31.53",
        "31.53.5K.9k.EN",
        vec![String::from("5K"), String::from("9k"), String::from("EN")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_194() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "Hk.8T.NN",
        "Hk.8T.NN.ql.e8",
        vec![String::from("ql"), String::from("e8")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_195() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "Hw.t8.VJ.c5",
        "Hw.t8.VJ.c5.gM",
        vec![String::from("gM")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_196() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "GL",
        "GL.RM.xf.pX.ZE.zX.lP.S1",
        vec![
            String::from("RM"),
            String::from("xf"),
            String::from("pX"),
            String::from("ZE"),
            String::from("zX"),
            String::from("lP"),
            String::from("S1"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_197() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "KF.kR",
        "KF.kR.2L.PT.l6.cf.HJ.i7",
        vec![
            String::from("2L"),
            String::from("PT"),
            String::from("l6"),
            String::from("cf"),
            String::from("HJ"),
            String::from("i7"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_198() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "p1.Mh.2N.DE",
        "p1.Mh.2N.DE.rZ.ui.Vg.3L",
        vec![
            String::from("rZ"),
            String::from("ui"),
            String::from("Vg"),
            String::from("3L"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_199() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "6X.iy.P9.4T.Xq.5i",
        "6X.iy.P9.4T.Xq.5i.jY.jm",
        vec![String::from("jY"), String::from("jm")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_200() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "Qa.ZK.dW.06.3b.2m.rQ",
        "Qa.ZK.dW.06.3b.2m.rQ.v5",
        vec![String::from("v5")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_201() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "JE",
        "JE.Z0.Ax.wx.n3.Ho.tO.99.ZU.Fw",
        vec![
            String::from("Z0"),
            String::from("Ax"),
            String::from("wx"),
            String::from("n3"),
            String::from("Ho"),
            String::from("tO"),
            String::from("99"),
            String::from("ZU"),
            String::from("Fw"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_202() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "Wl.yg",
        "Wl.yg.8V.r2.ER.E7.5P.i8.99.YW",
        vec![
            String::from("8V"),
            String::from("r2"),
            String::from("ER"),
            String::from("E7"),
            String::from("5P"),
            String::from("i8"),
            String::from("99"),
            String::from("YW"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_203() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "76.WX.x2.wT.QW",
        "76.WX.x2.wT.QW.ja.Lf.VY.Kn.F4",
        vec![
            String::from("ja"),
            String::from("Lf"),
            String::from("VY"),
            String::from("Kn"),
            String::from("F4"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_204() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "0S.gc.DV.al.n8.dR.TH",
        "0S.gc.DV.al.n8.dR.TH.PW.Ec.Wt",
        vec![String::from("PW"), String::from("Ec"), String::from("Wt")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_205() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "u6.PX.5L.95.IU.xv.zB.HK",
        "u6.PX.5L.95.IU.xv.zB.HK.Wn.el",
        vec![String::from("Wn"), String::from("el")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_206() {
    let k = 2;
    let gamma = 8;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "20.Tz.lm.TI.Wh.MB.6e.Br.L5",
        "20.Tz.lm.TI.Wh.MB.6e.Br.L5.IB",
        vec![String::from("IB")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_207() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(scheme, "XH", "XH.GE", vec![String::from("GE")]);
}

#[test]
fn unbounded_hibe_auto_gen_test_208() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "NU",
        "NU.nf.ze.7P.PK",
        vec![
            String::from("nf"),
            String::from("ze"),
            String::from("7P"),
            String::from("PK"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_209() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "2i.xK",
        "2i.xK.ht.Ib.oa",
        vec![String::from("ht"), String::from("Ib"), String::from("oa")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_210() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "tB.Ba.Si",
        "tB.Ba.Si.u7.Xe",
        vec![String::from("u7"), String::from("Xe")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_211() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "2F.Gt.Zp.b7",
        "2F.Gt.Zp.b7.2h",
        vec![String::from("2h")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_212() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "Si",
        "Si.SE.LO.VW.Pr.LS.0m.Ii",
        vec![
            String::from("SE"),
            String::from("LO"),
            String::from("VW"),
            String::from("Pr"),
            String::from("LS"),
            String::from("0m"),
            String::from("Ii"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_213() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "tW.t9",
        "tW.t9.au.1O.G8.68.CQ.Ox",
        vec![
            String::from("au"),
            String::from("1O"),
            String::from("G8"),
            String::from("68"),
            String::from("CQ"),
            String::from("Ox"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_214() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "we.uX.GR.Ru",
        "we.uX.GR.Ru.fl.tj.Zs.Zt",
        vec![
            String::from("fl"),
            String::from("tj"),
            String::from("Zs"),
            String::from("Zt"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_215() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "Jp.aT.pm.CS.wx.qF",
        "Jp.aT.pm.CS.wx.qF.fB.jI",
        vec![String::from("fB"), String::from("jI")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_216() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "rk.7v.4l.He.X7.fw.uF",
        "rk.7v.4l.He.X7.fw.uF.uy",
        vec![String::from("uy")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_217() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "WG",
        "WG.9X.3z.hW.a9.mo.Nr.66.aw.YV",
        vec![
            String::from("9X"),
            String::from("3z"),
            String::from("hW"),
            String::from("a9"),
            String::from("mo"),
            String::from("Nr"),
            String::from("66"),
            String::from("aw"),
            String::from("YV"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_218() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "Hc.Af",
        "Hc.Af.eM.vJ.qw.Mn.HH.q7.KQ.Se",
        vec![
            String::from("eM"),
            String::from("vJ"),
            String::from("qw"),
            String::from("Mn"),
            String::from("HH"),
            String::from("q7"),
            String::from("KQ"),
            String::from("Se"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_219() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "IL.2M.Aw.cx.QC",
        "IL.2M.Aw.cx.QC.EP.15.HA.el.tA",
        vec![
            String::from("EP"),
            String::from("15"),
            String::from("HA"),
            String::from("el"),
            String::from("tA"),
        ],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_220() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "qY.Ss.Ka.CQ.aw.jp.mp",
        "qY.Ss.Ka.CQ.aw.jp.mp.Is.zC.P8",
        vec![String::from("Is"), String::from("zC"), String::from("P8")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_221() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "je.Sd.Ij.x1.WG.B1.RJ.Co",
        "je.Sd.Ij.x1.WG.B1.RJ.Co.oy.PV",
        vec![String::from("oy"), String::from("PV")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_222() {
    let k = 2;
    let gamma = 16;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "pK.NY.My.PZ.Ty.NM.fY.rp.sT",
        "pK.NY.My.PZ.Ty.NM.fY.rp.sT.R0",
        vec![String::from("R0")],
    );
}
