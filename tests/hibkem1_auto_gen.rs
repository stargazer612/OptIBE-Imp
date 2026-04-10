mod common;
pub use common::*;

use ibe_schemes::standard::hibkem1::HIBKEM1;

#[test]
fn hibkem1_auto_gen_test_1() {
    let k = 1;
    let max_levels = 1;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "SD", "SD");
}

#[test]
fn hibkem1_auto_gen_test_2() {
    let k = 1;
    let max_levels = 2;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "uC", "uC");
}

#[test]
fn hibkem1_auto_gen_test_3() {
    let k = 1;
    let max_levels = 2;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "f7.bQ", "f7.bQ");
}

#[test]
fn hibkem1_auto_gen_test_4() {
    let k = 1;
    let max_levels = 4;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "Ia", "Ia");
}

#[test]
fn hibkem1_auto_gen_test_5() {
    let k = 1;
    let max_levels = 4;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "bS.Zn", "bS.Zn");
}

#[test]
fn hibkem1_auto_gen_test_6() {
    let k = 1;
    let max_levels = 4;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "EE.OG.DD", "EE.OG.DD");
}

#[test]
fn hibkem1_auto_gen_test_7() {
    let k = 1;
    let max_levels = 4;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "AW.Oy.nJ.SM", "AW.Oy.nJ.SM");
}

#[test]
fn hibkem1_auto_gen_test_8() {
    let k = 1;
    let max_levels = 8;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "Ri", "Ri");
}

#[test]
fn hibkem1_auto_gen_test_9() {
    let k = 1;
    let max_levels = 8;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "XJ.0g", "XJ.0g");
}

#[test]
fn hibkem1_auto_gen_test_10() {
    let k = 1;
    let max_levels = 8;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "zC.fS.6d.51", "zC.fS.6d.51");
}

#[test]
fn hibkem1_auto_gen_test_11() {
    let k = 1;
    let max_levels = 8;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "7U.an.VK.J7.NE.O6", "7U.an.VK.J7.NE.O6");
}

#[test]
fn hibkem1_auto_gen_test_12() {
    let k = 1;
    let max_levels = 8;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "8j.tv.oO.kW.0v.em.kS", "8j.tv.oO.kW.0v.em.kS");
}

#[test]
fn hibkem1_auto_gen_test_13() {
    let k = 1;
    let max_levels = 8;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "Ac.Bw.Jx.n1.BV.X5.xN.kS", "Ac.Bw.Jx.n1.BV.X5.xN.kS");
}

#[test]
fn hibkem1_auto_gen_test_14() {
    let k = 1;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "QW", "QW");
}

#[test]
fn hibkem1_auto_gen_test_15() {
    let k = 1;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "Az.nx", "Az.nx");
}

#[test]
fn hibkem1_auto_gen_test_16() {
    let k = 1;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "dt.JZ.gb.LP.uN", "dt.JZ.gb.LP.uN");
}

#[test]
fn hibkem1_auto_gen_test_17() {
    let k = 1;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "ms.9B.Ik.p9.TB.cX.xU", "ms.9B.Ik.p9.TB.cX.xU");
}

#[test]
fn hibkem1_auto_gen_test_18() {
    let k = 1;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "4c.uf.mN.4k.BC.BS.VD.LQ", "4c.uf.mN.4k.BC.BS.VD.LQ");
}

#[test]
fn hibkem1_auto_gen_test_19() {
    let k = 1;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "s2.q4.QD.2m.4b.1P.rh.91.Tl",
        "s2.q4.QD.2m.4b.1P.rh.91.Tl",
    );
}

#[test]
fn hibkem1_auto_gen_test_20() {
    let k = 1;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "RO.eT.9S.4h.LK.O4.36.Vr.2R.Oc",
        "RO.eT.9S.4h.LK.O4.36.Vr.2R.Oc",
    );
}

#[test]
fn hibkem1_auto_gen_test_21() {
    let k = 1;
    let max_levels = 1;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "rr", "rr");
}

#[test]
fn hibkem1_auto_gen_test_22() {
    let k = 1;
    let max_levels = 2;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "Lj", "Lj");
}

#[test]
fn hibkem1_auto_gen_test_23() {
    let k = 1;
    let max_levels = 2;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "dl.Y5", "dl.Y5");
}

#[test]
fn hibkem1_auto_gen_test_24() {
    let k = 1;
    let max_levels = 4;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "rN", "rN");
}

#[test]
fn hibkem1_auto_gen_test_25() {
    let k = 1;
    let max_levels = 4;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "u3.7l", "u3.7l");
}

#[test]
fn hibkem1_auto_gen_test_26() {
    let k = 1;
    let max_levels = 4;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "xc.wV.ca", "xc.wV.ca");
}

#[test]
fn hibkem1_auto_gen_test_27() {
    let k = 1;
    let max_levels = 4;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "v1.8Y.Mw.5C", "v1.8Y.Mw.5C");
}

#[test]
fn hibkem1_auto_gen_test_28() {
    let k = 1;
    let max_levels = 8;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "pV", "pV");
}

#[test]
fn hibkem1_auto_gen_test_29() {
    let k = 1;
    let max_levels = 8;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "bt.00", "bt.00");
}

#[test]
fn hibkem1_auto_gen_test_30() {
    let k = 1;
    let max_levels = 8;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "Kv.2w.Sw.KM", "Kv.2w.Sw.KM");
}

#[test]
fn hibkem1_auto_gen_test_31() {
    let k = 1;
    let max_levels = 8;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "6V.xc.vq.JS.Fq.p4", "6V.xc.vq.JS.Fq.p4");
}

#[test]
fn hibkem1_auto_gen_test_32() {
    let k = 1;
    let max_levels = 8;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "Pb.6J.GK.Dp.7c.4F.oU", "Pb.6J.GK.Dp.7c.4F.oU");
}

#[test]
fn hibkem1_auto_gen_test_33() {
    let k = 1;
    let max_levels = 8;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "wl.kx.XK.vf.UV.mn.ke.nO", "wl.kx.XK.vf.UV.mn.ke.nO");
}

#[test]
fn hibkem1_auto_gen_test_34() {
    let k = 1;
    let max_levels = 10;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "79", "79");
}

#[test]
fn hibkem1_auto_gen_test_35() {
    let k = 1;
    let max_levels = 10;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "1E.tH", "1E.tH");
}

#[test]
fn hibkem1_auto_gen_test_36() {
    let k = 1;
    let max_levels = 10;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "AY.vH.Si.iq.iO", "AY.vH.Si.iq.iO");
}

#[test]
fn hibkem1_auto_gen_test_37() {
    let k = 1;
    let max_levels = 10;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "aF.sD.hN.Dt.4I.Zf.kS", "aF.sD.hN.Dt.4I.Zf.kS");
}

#[test]
fn hibkem1_auto_gen_test_38() {
    let k = 1;
    let max_levels = 10;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "K6.bc.I2.5s.QZ.GM.Vg.c3", "K6.bc.I2.5s.QZ.GM.Vg.c3");
}

#[test]
fn hibkem1_auto_gen_test_39() {
    let k = 1;
    let max_levels = 10;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "55.mI.n6.hb.Lu.gg.j3.DM.ND",
        "55.mI.n6.hb.Lu.gg.j3.DM.ND",
    );
}

#[test]
fn hibkem1_auto_gen_test_40() {
    let k = 1;
    let max_levels = 10;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "OA.WW.d4.6K.Nh.pR.zr.t0.6E.Li",
        "OA.WW.d4.6K.Nh.pR.zr.t0.6E.Li",
    );
}

#[test]
fn hibkem1_auto_gen_test_41() {
    let k = 1;
    let max_levels = 1;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "Br", "Br");
}

#[test]
fn hibkem1_auto_gen_test_42() {
    let k = 1;
    let max_levels = 2;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "7I", "7I");
}

#[test]
fn hibkem1_auto_gen_test_43() {
    let k = 1;
    let max_levels = 2;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "xD.pw", "xD.pw");
}

#[test]
fn hibkem1_auto_gen_test_44() {
    let k = 1;
    let max_levels = 4;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "T9", "T9");
}

#[test]
fn hibkem1_auto_gen_test_45() {
    let k = 1;
    let max_levels = 4;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "U8.d2", "U8.d2");
}

#[test]
fn hibkem1_auto_gen_test_46() {
    let k = 1;
    let max_levels = 4;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "e5.kO.t6", "e5.kO.t6");
}

#[test]
fn hibkem1_auto_gen_test_47() {
    let k = 1;
    let max_levels = 4;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "M3.jd.90.Yd", "M3.jd.90.Yd");
}

#[test]
fn hibkem1_auto_gen_test_48() {
    let k = 1;
    let max_levels = 8;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "oC", "oC");
}

#[test]
fn hibkem1_auto_gen_test_49() {
    let k = 1;
    let max_levels = 8;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "nA.5q", "nA.5q");
}

#[test]
fn hibkem1_auto_gen_test_50() {
    let k = 1;
    let max_levels = 8;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "QC.2Y.54.eG", "QC.2Y.54.eG");
}

#[test]
fn hibkem1_auto_gen_test_51() {
    let k = 1;
    let max_levels = 8;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "1T.FB.on.HV.1q.G0", "1T.FB.on.HV.1q.G0");
}

#[test]
fn hibkem1_auto_gen_test_52() {
    let k = 1;
    let max_levels = 8;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "gZ.Xk.wq.Fa.ae.ZQ.PK", "gZ.Xk.wq.Fa.ae.ZQ.PK");
}

#[test]
fn hibkem1_auto_gen_test_53() {
    let k = 1;
    let max_levels = 8;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "jU.P2.Lc.Jp.zq.Of.0E.Vx", "jU.P2.Lc.Jp.zq.Of.0E.Vx");
}

#[test]
fn hibkem1_auto_gen_test_54() {
    let k = 1;
    let max_levels = 10;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "S0", "S0");
}

#[test]
fn hibkem1_auto_gen_test_55() {
    let k = 1;
    let max_levels = 10;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "Pq.qj", "Pq.qj");
}

#[test]
fn hibkem1_auto_gen_test_56() {
    let k = 1;
    let max_levels = 10;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "Bz.JX.3p.x1.5o", "Bz.JX.3p.x1.5o");
}

#[test]
fn hibkem1_auto_gen_test_57() {
    let k = 1;
    let max_levels = 10;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "gE.BQ.aE.aq.Ul.y1.xD", "gE.BQ.aE.aq.Ul.y1.xD");
}

#[test]
fn hibkem1_auto_gen_test_58() {
    let k = 1;
    let max_levels = 10;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "SN.sx.1T.uF.dQ.be.Ep.5p", "SN.sx.1T.uF.dQ.be.Ep.5p");
}

#[test]
fn hibkem1_auto_gen_test_59() {
    let k = 1;
    let max_levels = 10;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "5B.dW.C9.37.kw.OW.tz.vf.Lu",
        "5B.dW.C9.37.kw.OW.tz.vf.Lu",
    );
}

#[test]
fn hibkem1_auto_gen_test_60() {
    let k = 1;
    let max_levels = 10;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "AV.Qc.nw.2Z.R4.WV.lp.2Y.em.PW",
        "AV.Qc.nw.2Z.R4.WV.lp.2Y.em.PW",
    );
}

#[test]
fn hibkem1_auto_gen_test_61() {
    let k = 2;
    let max_levels = 1;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "pn", "pn");
}

#[test]
fn hibkem1_auto_gen_test_62() {
    let k = 2;
    let max_levels = 2;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "B5", "B5");
}

#[test]
fn hibkem1_auto_gen_test_63() {
    let k = 2;
    let max_levels = 2;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "1d.jX", "1d.jX");
}

#[test]
fn hibkem1_auto_gen_test_64() {
    let k = 2;
    let max_levels = 4;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "KS", "KS");
}

#[test]
fn hibkem1_auto_gen_test_65() {
    let k = 2;
    let max_levels = 4;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "hG.n1", "hG.n1");
}

#[test]
fn hibkem1_auto_gen_test_66() {
    let k = 2;
    let max_levels = 4;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "Kp.mi.wI", "Kp.mi.wI");
}

#[test]
fn hibkem1_auto_gen_test_67() {
    let k = 2;
    let max_levels = 4;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "Oo.Ym.NG.gM", "Oo.Ym.NG.gM");
}

#[test]
fn hibkem1_auto_gen_test_68() {
    let k = 2;
    let max_levels = 8;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "vh", "vh");
}

#[test]
fn hibkem1_auto_gen_test_69() {
    let k = 2;
    let max_levels = 8;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "na.p2", "na.p2");
}

#[test]
fn hibkem1_auto_gen_test_70() {
    let k = 2;
    let max_levels = 8;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "e5.6c.51.g7", "e5.6c.51.g7");
}

#[test]
fn hibkem1_auto_gen_test_71() {
    let k = 2;
    let max_levels = 8;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "WS.3l.Xf.oV.gE.Z8", "WS.3l.Xf.oV.gE.Z8");
}

#[test]
fn hibkem1_auto_gen_test_72() {
    let k = 2;
    let max_levels = 8;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "wu.Lu.ch.qU.cQ.JB.lt", "wu.Lu.ch.qU.cQ.JB.lt");
}

#[test]
fn hibkem1_auto_gen_test_73() {
    let k = 2;
    let max_levels = 8;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "9z.Yq.oz.cg.gT.2m.9n.We", "9z.Yq.oz.cg.gT.2m.9n.We");
}

#[test]
fn hibkem1_auto_gen_test_74() {
    let k = 2;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "Qn", "Qn");
}

#[test]
fn hibkem1_auto_gen_test_75() {
    let k = 2;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "9L.jf", "9L.jf");
}

#[test]
fn hibkem1_auto_gen_test_76() {
    let k = 2;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "Lo.dY.do.y1.zN", "Lo.dY.do.y1.zN");
}

#[test]
fn hibkem1_auto_gen_test_77() {
    let k = 2;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "fQ.2V.fL.j6.jS.tf.uy", "fQ.2V.fL.j6.jS.tf.uy");
}

#[test]
fn hibkem1_auto_gen_test_78() {
    let k = 2;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "6X.bs.xU.Jj.vq.Ni.wy.kh", "6X.bs.xU.Jj.vq.Ni.wy.kh");
}

#[test]
fn hibkem1_auto_gen_test_79() {
    let k = 2;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "gp.tY.eK.a2.qP.dF.tH.jr.Ya",
        "gp.tY.eK.a2.qP.dF.tH.jr.Ya",
    );
}

#[test]
fn hibkem1_auto_gen_test_80() {
    let k = 2;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "1m.Nh.Zx.qX.II.bj.dS.II.s4.T6",
        "1m.Nh.Zx.qX.II.bj.dS.II.s4.T6",
    );
}

#[test]
fn hibkem1_auto_gen_test_81() {
    let k = 2;
    let max_levels = 1;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "Dy", "Dy");
}

#[test]
fn hibkem1_auto_gen_test_82() {
    let k = 2;
    let max_levels = 2;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "Zh", "Zh");
}

#[test]
fn hibkem1_auto_gen_test_83() {
    let k = 2;
    let max_levels = 2;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "6Y.rK", "6Y.rK");
}

#[test]
fn hibkem1_auto_gen_test_84() {
    let k = 2;
    let max_levels = 4;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "wk", "wk");
}

#[test]
fn hibkem1_auto_gen_test_85() {
    let k = 2;
    let max_levels = 4;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "Wj.A9", "Wj.A9");
}

#[test]
fn hibkem1_auto_gen_test_86() {
    let k = 2;
    let max_levels = 4;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "Mf.zp.0i", "Mf.zp.0i");
}

#[test]
fn hibkem1_auto_gen_test_87() {
    let k = 2;
    let max_levels = 4;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "So.82.iH.UM", "So.82.iH.UM");
}

#[test]
fn hibkem1_auto_gen_test_88() {
    let k = 2;
    let max_levels = 8;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "18", "18");
}

#[test]
fn hibkem1_auto_gen_test_89() {
    let k = 2;
    let max_levels = 8;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "Sq.oN", "Sq.oN");
}

#[test]
fn hibkem1_auto_gen_test_90() {
    let k = 2;
    let max_levels = 8;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "wy.hU.II.yJ", "wy.hU.II.yJ");
}

#[test]
fn hibkem1_auto_gen_test_91() {
    let k = 2;
    let max_levels = 8;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "xJ.Ui.pp.DF.10.9y", "xJ.Ui.pp.DF.10.9y");
}

#[test]
fn hibkem1_auto_gen_test_92() {
    let k = 2;
    let max_levels = 8;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "KS.H5.Jw.X1.iA.f8.LB", "KS.H5.Jw.X1.iA.f8.LB");
}

#[test]
fn hibkem1_auto_gen_test_93() {
    let k = 2;
    let max_levels = 8;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "g6.UO.2G.hv.D6.QD.ve.Zj", "g6.UO.2G.hv.D6.QD.ve.Zj");
}

#[test]
fn hibkem1_auto_gen_test_94() {
    let k = 2;
    let max_levels = 10;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "99", "99");
}

#[test]
fn hibkem1_auto_gen_test_95() {
    let k = 2;
    let max_levels = 10;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "SE.eU", "SE.eU");
}

#[test]
fn hibkem1_auto_gen_test_96() {
    let k = 2;
    let max_levels = 10;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "8w.Wl.kN.BZ.36", "8w.Wl.kN.BZ.36");
}

#[test]
fn hibkem1_auto_gen_test_97() {
    let k = 2;
    let max_levels = 10;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "6R.PL.De.Q0.Dg.Ks.yi", "6R.PL.De.Q0.Dg.Ks.yi");
}

#[test]
fn hibkem1_auto_gen_test_98() {
    let k = 2;
    let max_levels = 10;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "Pq.1g.Iv.Lz.mZ.Yn.Oh.LB", "Pq.1g.Iv.Lz.mZ.Yn.Oh.LB");
}

#[test]
fn hibkem1_auto_gen_test_99() {
    let k = 2;
    let max_levels = 10;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "bC.of.XT.nC.mT.h6.dS.rc.Jq",
        "bC.of.XT.nC.mT.h6.dS.rc.Jq",
    );
}

#[test]
fn hibkem1_auto_gen_test_100() {
    let k = 2;
    let max_levels = 10;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "fW.L9.1r.fI.Yv.TA.UI.MO.tg.i7",
        "fW.L9.1r.fI.Yv.TA.UI.MO.tg.i7",
    );
}

#[test]
fn hibkem1_auto_gen_test_101() {
    let k = 2;
    let max_levels = 1;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "Sm", "Sm");
}

#[test]
fn hibkem1_auto_gen_test_102() {
    let k = 2;
    let max_levels = 2;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "Gl", "Gl");
}

#[test]
fn hibkem1_auto_gen_test_103() {
    let k = 2;
    let max_levels = 2;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "dl.fI", "dl.fI");
}

#[test]
fn hibkem1_auto_gen_test_104() {
    let k = 2;
    let max_levels = 4;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "ds", "ds");
}

#[test]
fn hibkem1_auto_gen_test_105() {
    let k = 2;
    let max_levels = 4;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "RH.mS", "RH.mS");
}

#[test]
fn hibkem1_auto_gen_test_106() {
    let k = 2;
    let max_levels = 4;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "RN.SF.d1", "RN.SF.d1");
}

#[test]
fn hibkem1_auto_gen_test_107() {
    let k = 2;
    let max_levels = 4;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "DZ.wz.Rw.ie", "DZ.wz.Rw.ie");
}

#[test]
fn hibkem1_auto_gen_test_108() {
    let k = 2;
    let max_levels = 8;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "X5", "X5");
}

#[test]
fn hibkem1_auto_gen_test_109() {
    let k = 2;
    let max_levels = 8;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "fZ.WQ", "fZ.WQ");
}

#[test]
fn hibkem1_auto_gen_test_110() {
    let k = 2;
    let max_levels = 8;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "UH.LT.q8.Vk", "UH.LT.q8.Vk");
}

#[test]
fn hibkem1_auto_gen_test_111() {
    let k = 2;
    let max_levels = 8;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "vR.Tr.Yh.Kd.7b.iU", "vR.Tr.Yh.Kd.7b.iU");
}

#[test]
fn hibkem1_auto_gen_test_112() {
    let k = 2;
    let max_levels = 8;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "MK.tl.aF.7L.Zp.u1.yw", "MK.tl.aF.7L.Zp.u1.yw");
}

#[test]
fn hibkem1_auto_gen_test_113() {
    let k = 2;
    let max_levels = 8;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "Nm.RD.g7.Ke.io.L5.6Q.TM", "Nm.RD.g7.Ke.io.L5.6Q.TM");
}

#[test]
fn hibkem1_auto_gen_test_114() {
    let k = 2;
    let max_levels = 10;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "BI", "BI");
}

#[test]
fn hibkem1_auto_gen_test_115() {
    let k = 2;
    let max_levels = 10;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "Pd.JJ", "Pd.JJ");
}

#[test]
fn hibkem1_auto_gen_test_116() {
    let k = 2;
    let max_levels = 10;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "oV.BC.SH.40.8p", "oV.BC.SH.40.8p");
}

#[test]
fn hibkem1_auto_gen_test_117() {
    let k = 2;
    let max_levels = 10;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "yo.sX.dL.DG.V4.1D.t6", "yo.sX.dL.DG.V4.1D.t6");
}

#[test]
fn hibkem1_auto_gen_test_118() {
    let k = 2;
    let max_levels = 10;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(scheme, "Ly.oJ.Yw.I2.cC.fL.DI.mG", "Ly.oJ.Yw.I2.cC.fL.DI.mG");
}

#[test]
fn hibkem1_auto_gen_test_119() {
    let k = 2;
    let max_levels = 10;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "5h.SK.wS.qS.CV.H2.x3.gr.8p",
        "5h.SK.wS.qS.CV.H2.x3.gr.8p",
    );
}

#[test]
fn hibkem1_auto_gen_test_120() {
    let k = 2;
    let max_levels = 10;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_decrypt_ok(
        scheme,
        "mL.AB.rv.Ba.8n.yQ.Ae.P8.nn.5u",
        "mL.AB.rv.Ba.8n.yQ.Ae.P8.nn.5u",
    );
}

#[test]
fn hibkem1_auto_gen_test_121() {
    let k = 1;
    let max_levels = 2;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "ol", "ol", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_122() {
    let k = 1;
    let max_levels = 4;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "7t", "7t", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_123() {
    let k = 1;
    let max_levels = 4;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "xe.pw", "xe.pw", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_124() {
    let k = 1;
    let max_levels = 4;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "4z.3E.JF", "4z.3E.JF", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_125() {
    let k = 1;
    let max_levels = 8;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "om", "om", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_126() {
    let k = 1;
    let max_levels = 8;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "KM.ZP", "KM.ZP", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_127() {
    let k = 1;
    let max_levels = 8;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "6Y.Mv.sb.zp", "6Y.Mv.sb.zp", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_128() {
    let k = 1;
    let max_levels = 8;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "Os.Ua.9g.dY.bq.Ug", "Os.Ua.9g.dY.bq.Ug", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_129() {
    let k = 1;
    let max_levels = 8;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "no.LO.8T.a5.U8.Qr.aT",
        "no.LO.8T.a5.U8.Qr.aT",
        vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_130() {
    let k = 1;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "vq", "vq", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_131() {
    let k = 1;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "Qa.oz", "Qa.oz", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_132() {
    let k = 1;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "Q7.dQ.nz.Sh.fV", "Q7.dQ.nz.Sh.fV", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_133() {
    let k = 1;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "Mf.ds.4Y.Br.Tn.zD.1S",
        "Mf.ds.4Y.Br.Tn.zD.1S",
        vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_134() {
    let k = 1;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "8e.ZU.JJ.9q.Er.4y.Za.wf",
        "8e.ZU.JJ.9q.Er.4y.Za.wf",
        vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_135() {
    let k = 1;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "H9.Jm.sx.P0.Gd.6M.jw.3p.cw",
        "H9.Jm.sx.P0.Gd.6M.jw.3p.cw",
        vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_136() {
    let k = 1;
    let max_levels = 2;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "Uh", "Uh", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_137() {
    let k = 1;
    let max_levels = 4;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "ey", "ey", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_138() {
    let k = 1;
    let max_levels = 4;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "ok.U1", "ok.U1", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_139() {
    let k = 1;
    let max_levels = 4;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "1x.fM.3W", "1x.fM.3W", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_140() {
    let k = 1;
    let max_levels = 8;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "Tr", "Tr", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_141() {
    let k = 1;
    let max_levels = 8;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "jq.EJ", "jq.EJ", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_142() {
    let k = 1;
    let max_levels = 8;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "eR.In.9p.ou", "eR.In.9p.ou", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_143() {
    let k = 1;
    let max_levels = 8;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "0o.A2.bJ.0R.sf.p0", "0o.A2.bJ.0R.sf.p0", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_144() {
    let k = 1;
    let max_levels = 8;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "sz.QO.eN.zP.5M.Qs.Vi",
        "sz.QO.eN.zP.5M.Qs.Vi",
        vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_145() {
    let k = 1;
    let max_levels = 10;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "au", "au", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_146() {
    let k = 1;
    let max_levels = 10;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "ks.38", "ks.38", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_147() {
    let k = 1;
    let max_levels = 10;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "dV.lp.WN.TJ.K4", "dV.lp.WN.TJ.K4", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_148() {
    let k = 1;
    let max_levels = 10;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "EQ.Xz.3y.NO.Fw.3T.Mf",
        "EQ.Xz.3y.NO.Fw.3T.Mf",
        vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_149() {
    let k = 1;
    let max_levels = 10;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "QL.ic.lG.JG.Gk.mr.Al.sp",
        "QL.ic.lG.JG.Gk.mr.Al.sp",
        vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_150() {
    let k = 1;
    let max_levels = 10;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "VT.hA.vg.vp.i0.BG.Dr.02.Qb",
        "VT.hA.vg.vp.i0.BG.Dr.02.Qb",
        vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_151() {
    let k = 1;
    let max_levels = 2;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "aN", "aN", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_152() {
    let k = 1;
    let max_levels = 4;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "pQ", "pQ", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_153() {
    let k = 1;
    let max_levels = 4;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "yB.QM", "yB.QM", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_154() {
    let k = 1;
    let max_levels = 4;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "uz.be.OW", "uz.be.OW", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_155() {
    let k = 1;
    let max_levels = 8;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "Ip", "Ip", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_156() {
    let k = 1;
    let max_levels = 8;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "mi.7P", "mi.7P", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_157() {
    let k = 1;
    let max_levels = 8;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "si.yx.C4.Lj", "si.yx.C4.Lj", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_158() {
    let k = 1;
    let max_levels = 8;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "t8.5S.jp.13.0E.g2", "t8.5S.jp.13.0E.g2", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_159() {
    let k = 1;
    let max_levels = 8;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "bb.ZK.OD.ZE.mX.Lc.nE",
        "bb.ZK.OD.ZE.mX.Lc.nE",
        vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_160() {
    let k = 1;
    let max_levels = 10;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "OO", "OO", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_161() {
    let k = 1;
    let max_levels = 10;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "QN.NB", "QN.NB", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_162() {
    let k = 1;
    let max_levels = 10;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "yT.To.JN.rK.XP", "yT.To.JN.rK.XP", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_163() {
    let k = 1;
    let max_levels = 10;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "Jm.47.WR.vj.EZ.ZG.7K",
        "Jm.47.WR.vj.EZ.ZG.7K",
        vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_164() {
    let k = 1;
    let max_levels = 10;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "A1.nQ.iq.5Y.d3.1q.eX.k0",
        "A1.nQ.iq.5Y.d3.1q.eX.k0",
        vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_165() {
    let k = 1;
    let max_levels = 10;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "KN.2q.sG.3J.mw.Aw.Tc.0H.vw",
        "KN.2q.sG.3J.mw.Aw.Tc.0H.vw",
        vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_166() {
    let k = 2;
    let max_levels = 2;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "pe", "pe", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_167() {
    let k = 2;
    let max_levels = 4;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "jq", "jq", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_168() {
    let k = 2;
    let max_levels = 4;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "K4.2U", "K4.2U", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_169() {
    let k = 2;
    let max_levels = 4;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "wc.rL.tz", "wc.rL.tz", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_170() {
    let k = 2;
    let max_levels = 8;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "ox", "ox", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_171() {
    let k = 2;
    let max_levels = 8;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "14.sa", "14.sa", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_172() {
    let k = 2;
    let max_levels = 8;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "YX.G2.y7.Ek", "YX.G2.y7.Ek", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_173() {
    let k = 2;
    let max_levels = 8;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "Yp.kR.Xp.Fi.gm.Dx", "Yp.kR.Xp.Fi.gm.Dx", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_174() {
    let k = 2;
    let max_levels = 8;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "GK.VK.ja.uQ.9F.Za.j5",
        "GK.VK.ja.uQ.9F.Za.j5",
        vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_175() {
    let k = 2;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "mT", "mT", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_176() {
    let k = 2;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "AJ.r7", "AJ.r7", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_177() {
    let k = 2;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "5Z.Nf.kw.4S.ii", "5Z.Nf.kw.4S.ii", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_178() {
    let k = 2;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "zt.xp.hR.5o.ZJ.Fg.k6",
        "zt.xp.hR.5o.ZJ.Fg.k6",
        vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_179() {
    let k = 2;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "pF.KE.6u.c7.xI.8P.G4.m8",
        "pF.KE.6u.c7.xI.8P.G4.m8",
        vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_180() {
    let k = 2;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "zl.LE.Z3.Uq.gP.SP.ap.Dj.Ht",
        "zl.LE.Z3.Uq.gP.SP.ap.Dj.Ht",
        vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_181() {
    let k = 2;
    let max_levels = 2;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "lY", "lY", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_182() {
    let k = 2;
    let max_levels = 4;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "8C", "8C", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_183() {
    let k = 2;
    let max_levels = 4;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "dR.ZN", "dR.ZN", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_184() {
    let k = 2;
    let max_levels = 4;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "GH.ya.0Z", "GH.ya.0Z", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_185() {
    let k = 2;
    let max_levels = 8;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "P0", "P0", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_186() {
    let k = 2;
    let max_levels = 8;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "jZ.tG", "jZ.tG", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_187() {
    let k = 2;
    let max_levels = 8;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "G9.7k.DD.c4", "G9.7k.DD.c4", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_188() {
    let k = 2;
    let max_levels = 8;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "hl.QI.Z3.Si.Bi.iZ", "hl.QI.Z3.Si.Bi.iZ", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_189() {
    let k = 2;
    let max_levels = 8;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "1F.L8.VW.Ht.0f.nj.AG",
        "1F.L8.VW.Ht.0f.nj.AG",
        vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_190() {
    let k = 2;
    let max_levels = 10;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "Fo", "Fo", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_191() {
    let k = 2;
    let max_levels = 10;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "AC.va", "AC.va", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_192() {
    let k = 2;
    let max_levels = 10;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "CJ.AD.uB.05.na", "CJ.AD.uB.05.na", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_193() {
    let k = 2;
    let max_levels = 10;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "34.Tk.dQ.8s.q6.sW.2f",
        "34.Tk.dQ.8s.q6.sW.2f",
        vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_194() {
    let k = 2;
    let max_levels = 10;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "uJ.7V.jk.ND.mb.6g.cL.CK",
        "uJ.7V.jk.ND.mb.6g.cL.CK",
        vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_195() {
    let k = 2;
    let max_levels = 10;
    let gamma = 8;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "KJ.GG.fZ.Qt.TB.22.4e.QY.PU",
        "KJ.GG.fZ.Qt.TB.22.4e.QY.PU",
        vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_196() {
    let k = 2;
    let max_levels = 2;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "mn", "mn", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_197() {
    let k = 2;
    let max_levels = 4;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "Zf", "Zf", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_198() {
    let k = 2;
    let max_levels = 4;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "ex.XK", "ex.XK", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_199() {
    let k = 2;
    let max_levels = 4;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "l5.Z2.eh", "l5.Z2.eh", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_200() {
    let k = 2;
    let max_levels = 8;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "Vy", "Vy", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_201() {
    let k = 2;
    let max_levels = 8;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "Qb.vW", "Qb.vW", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_202() {
    let k = 2;
    let max_levels = 8;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "Kg.dl.vK.Kc", "Kg.dl.vK.Kc", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_203() {
    let k = 2;
    let max_levels = 8;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "4N.Uc.eE.wF.l4.Vr", "4N.Uc.eE.wF.l4.Vr", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_204() {
    let k = 2;
    let max_levels = 8;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "Us.On.R8.mk.pm.gl.SO",
        "Us.On.R8.mk.pm.gl.SO",
        vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_205() {
    let k = 2;
    let max_levels = 10;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "dV", "dV", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_206() {
    let k = 2;
    let max_levels = 10;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "v0.c3", "v0.c3", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_207() {
    let k = 2;
    let max_levels = 10;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(scheme, "LK.lf.aq.lc.vI", "LK.lf.aq.lc.vI", vec![]);
}

#[test]
fn hibkem1_auto_gen_test_208() {
    let k = 2;
    let max_levels = 10;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "Yp.QS.LT.bX.WN.ZV.6z",
        "Yp.QS.LT.bX.WN.ZV.6z",
        vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_209() {
    let k = 2;
    let max_levels = 10;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "mA.uN.CL.3H.BB.AM.rm.NG",
        "mA.uN.CL.3H.BB.AM.rm.NG",
        vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_210() {
    let k = 2;
    let max_levels = 10;
    let gamma = 16;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
        scheme,
        "be.vj.05.wt.Oq.th.k4.4t.rz",
        "be.vj.05.wt.Oq.th.k4.4t.rz",
        vec![],
    );
}
