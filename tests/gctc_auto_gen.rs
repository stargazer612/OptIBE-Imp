mod common;
pub use common::*;

use ibe_schemes::idealized::gctc::GCTC;

#[test]
fn gctc_auto_gen_test_1() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "0U", "0U");
}

#[test]
fn gctc_auto_gen_test_2() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "3r", "3r.r6");
}

#[test]
fn gctc_auto_gen_test_3() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "xw.XJ", "xw.XJ");
}

#[test]
fn gctc_auto_gen_test_4() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "um", "um.3a.6n.YB.5L");
}

#[test]
fn gctc_auto_gen_test_5() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "bH.0a", "bH.0a.Mg.Ea.hz");
}

#[test]
fn gctc_auto_gen_test_6() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "2k.6m.Zy", "2k.6m.Zy.Ov.ax");
}

#[test]
fn gctc_auto_gen_test_7() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "cO.IY.Cb.h9", "cO.IY.Cb.h9.ad");
}

#[test]
fn gctc_auto_gen_test_8() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "4x.gd.zk.fm.Uy", "4x.gd.zk.fm.Uy");
}

#[test]
fn gctc_auto_gen_test_9() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "fQ", "fQ.SV.Kx.Bm.Ff.72.PS.D1");
}

#[test]
fn gctc_auto_gen_test_10() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "EI.9Q", "EI.9Q.PW.Pu.nU.Cv.8q.vN");
}

#[test]
fn gctc_auto_gen_test_11() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Mj.UV.ai.tH", "Mj.UV.ai.tH.7P.b7.fr.wB");
}

#[test]
fn gctc_auto_gen_test_12() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "To.ot.op.4A.fM.b8", "To.ot.op.4A.fM.b8.0p.PG");
}

#[test]
fn gctc_auto_gen_test_13() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "to.3U.aL.55.oc.CW.Bh", "to.3U.aL.55.oc.CW.Bh.DV");
}

#[test]
fn gctc_auto_gen_test_14() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Zc.DX.xB.DF.Tr.5C.GM.Ba", "Zc.DX.xB.DF.Tr.5C.GM.Ba");
}

#[test]
fn gctc_auto_gen_test_15() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "2z", "2z.xT.r5.ba.0o.Ix.eG.rS.iB.v4");
}

#[test]
fn gctc_auto_gen_test_16() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "67.Xq", "67.Xq.21.Ac.K1.Na.UU.jY.Dr.sT");
}

#[test]
fn gctc_auto_gen_test_17() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "ul.Sn.IU.Zj.dg", "ul.Sn.IU.Zj.dg.5u.6j.pK.6Z.yN");
}

#[test]
fn gctc_auto_gen_test_18() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "sb.Fs.Yj.sQ.jE.ay.l0",
        "sb.Fs.Yj.sQ.jE.ay.l0.4B.Yg.9S",
    );
}

#[test]
fn gctc_auto_gen_test_19() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "RJ.5d.hw.AN.ca.ZT.s9.d1",
        "RJ.5d.hw.AN.ca.ZT.s9.d1.2O.pG",
    );
}

#[test]
fn gctc_auto_gen_test_20() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "hF.5n.5w.7I.JW.0d.qj.Xs.r3",
        "hF.5n.5w.7I.JW.0d.qj.Xs.r3.hw",
    );
}

#[test]
fn gctc_auto_gen_test_21() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "wQ.P3.NV.xE.Oo.f0.fT.Mi.tv.5Q",
        "wQ.P3.NV.xE.Oo.f0.fT.Mi.tv.5Q",
    );
}

#[test]
fn gctc_auto_gen_test_22() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "8e", "8e");
}

#[test]
fn gctc_auto_gen_test_23() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "0a", "0a.RM");
}

#[test]
fn gctc_auto_gen_test_24() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "JR.zR", "JR.zR");
}

#[test]
fn gctc_auto_gen_test_25() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "oM", "oM.8y.Ur.gE.DA");
}

#[test]
fn gctc_auto_gen_test_26() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "dp.L6", "dp.L6.FV.1s.uy");
}

#[test]
fn gctc_auto_gen_test_27() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "HP.ve.Yg", "HP.ve.Yg.ZN.SH");
}

#[test]
fn gctc_auto_gen_test_28() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "HN.EB.Qd.DI", "HN.EB.Qd.DI.97");
}

#[test]
fn gctc_auto_gen_test_29() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "L0.1o.GB.Mg.hb", "L0.1o.GB.Mg.hb");
}

#[test]
fn gctc_auto_gen_test_30() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "HY", "HY.Pg.sU.qS.OP.CT.Ph.IK");
}

#[test]
fn gctc_auto_gen_test_31() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "5m.if", "5m.if.uN.gn.jx.St.n9.P5");
}

#[test]
fn gctc_auto_gen_test_32() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Pi.Lb.Jq.4P", "Pi.Lb.Jq.4P.4E.YP.nn.eT");
}

#[test]
fn gctc_auto_gen_test_33() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "yY.g9.XT.ak.r8.8F", "yY.g9.XT.ak.r8.8F.3H.xu");
}

#[test]
fn gctc_auto_gen_test_34() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "TV.Yu.14.Hc.zI.LA.lR", "TV.Yu.14.Hc.zI.LA.lR.TZ");
}

#[test]
fn gctc_auto_gen_test_35() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "ph.Xq.Py.al.8C.Mc.q0.gY", "ph.Xq.Py.al.8C.Mc.q0.gY");
}

#[test]
fn gctc_auto_gen_test_36() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "uU", "uU.di.0a.JV.Wp.jR.MZ.6E.Ie.yP");
}

#[test]
fn gctc_auto_gen_test_37() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "R8.fW", "R8.fW.h0.56.tV.Gx.97.fh.kM.Mq");
}

#[test]
fn gctc_auto_gen_test_38() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Nw.IW.CO.uA.Km", "Nw.IW.CO.uA.Km.8S.Ps.Rl.yT.jl");
}

#[test]
fn gctc_auto_gen_test_39() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Pj.tF.hb.RB.yO.WR.Id",
        "Pj.tF.hb.RB.yO.WR.Id.mP.kT.Ls",
    );
}

#[test]
fn gctc_auto_gen_test_40() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "vJ.ZO.c3.7c.zT.R2.pl.M7",
        "vJ.ZO.c3.7c.zT.R2.pl.M7.zZ.Yg",
    );
}

#[test]
fn gctc_auto_gen_test_41() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "Qz.LL.Im.gp.9Z.ZZ.Te.y6.Ao",
        "Qz.LL.Im.gp.9Z.ZZ.Te.y6.Ao.Cp",
    );
}

#[test]
fn gctc_auto_gen_test_42() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "cW.E2.tm.XQ.a6.mT.WK.Zc.7l.Yq",
        "cW.E2.tm.XQ.a6.mT.WK.Zc.7l.Yq",
    );
}

#[test]
fn gctc_auto_gen_test_43() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "HW", "HW");
}

#[test]
fn gctc_auto_gen_test_44() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "ZD", "ZD.Wm");
}

#[test]
fn gctc_auto_gen_test_45() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "oW.RJ", "oW.RJ");
}

#[test]
fn gctc_auto_gen_test_46() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "uE", "uE.5P.lr.fT.hg");
}

#[test]
fn gctc_auto_gen_test_47() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "gm.Ds", "gm.Ds.FT.Hx.UI");
}

#[test]
fn gctc_auto_gen_test_48() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "d1.3T.UB", "d1.3T.UB.vz.PR");
}

#[test]
fn gctc_auto_gen_test_49() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Xt.Sl.ry.Xz", "Xt.Sl.ry.Xz.Eh");
}

#[test]
fn gctc_auto_gen_test_50() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "h6.Tw.X7.rI.bN", "h6.Tw.X7.rI.bN");
}

#[test]
fn gctc_auto_gen_test_51() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "4o", "4o.un.dc.ow.8X.Zb.Yb.AK");
}

#[test]
fn gctc_auto_gen_test_52() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "6K.FZ", "6K.FZ.ov.Kf.rg.1B.Tw.a6");
}

#[test]
fn gctc_auto_gen_test_53() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "wV.Sd.zg.3y", "wV.Sd.zg.3y.bc.w2.el.eM");
}

#[test]
fn gctc_auto_gen_test_54() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "cG.T6.1L.MU.7F.wx", "cG.T6.1L.MU.7F.wx.g1.S0");
}

#[test]
fn gctc_auto_gen_test_55() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Dn.Cs.Fn.ip.it.Rz.gq", "Dn.Cs.Fn.ip.it.Rz.gq.bS");
}

#[test]
fn gctc_auto_gen_test_56() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Q9.Ip.JL.4I.N6.3e.v9.J2", "Q9.Ip.JL.4I.N6.3e.v9.J2");
}

#[test]
fn gctc_auto_gen_test_57() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Xz", "Xz.Cb.pp.8Q.Bp.U5.ss.IF.xL.Pb");
}

#[test]
fn gctc_auto_gen_test_58() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "14.I9", "14.I9.Pj.9Q.2C.C0.EP.1G.5W.nL");
}

#[test]
fn gctc_auto_gen_test_59() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "G2.Tx.hQ.kf.nN", "G2.Tx.hQ.kf.nN.uS.vu.kJ.De.Ua");
}

#[test]
fn gctc_auto_gen_test_60() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "H8.Ba.cl.KG.t2.1U.yN",
        "H8.Ba.cl.KG.t2.1U.yN.US.WE.tS",
    );
}

#[test]
fn gctc_auto_gen_test_61() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "JC.u1.6c.uO.jk.Z9.1v.cU",
        "JC.u1.6c.uO.jk.Z9.1v.cU.9F.vM",
    );
}

#[test]
fn gctc_auto_gen_test_62() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "WU.q4.Jy.DL.gz.La.QL.iX.cD",
        "WU.q4.Jy.DL.gz.La.QL.iX.cD.sY",
    );
}

#[test]
fn gctc_auto_gen_test_63() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "NQ.LA.RO.kO.Tu.9u.1j.uz.0S.c6",
        "NQ.LA.RO.kO.Tu.9u.1j.uz.0S.c6",
    );
}

#[test]
fn gctc_auto_gen_test_64() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "lL", "lL");
}

#[test]
fn gctc_auto_gen_test_65() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "ur", "ur.w3");
}

#[test]
fn gctc_auto_gen_test_66() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "3A.g9", "3A.g9");
}

#[test]
fn gctc_auto_gen_test_67() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "3H", "3H.nc.hs.zt.Ju");
}

#[test]
fn gctc_auto_gen_test_68() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "yQ.fN", "yQ.fN.QZ.Uo.oQ");
}

#[test]
fn gctc_auto_gen_test_69() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "2h.U6.P3", "2h.U6.P3.EA.aR");
}

#[test]
fn gctc_auto_gen_test_70() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Hm.m8.qW.xP", "Hm.m8.qW.xP.Vz");
}

#[test]
fn gctc_auto_gen_test_71() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Fj.Zy.Al.b2.Vp", "Fj.Zy.Al.b2.Vp");
}

#[test]
fn gctc_auto_gen_test_72() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "kA", "kA.5a.wX.wr.Pj.zh.gL.gs");
}

#[test]
fn gctc_auto_gen_test_73() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "dU.30", "dU.30.nH.Yr.gb.Ld.Uy.68");
}

#[test]
fn gctc_auto_gen_test_74() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "e5.Gg.YN.Gv", "e5.Gg.YN.Gv.1u.P5.mT.ke");
}

#[test]
fn gctc_auto_gen_test_75() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Gz.lq.JP.c1.Uj.gv", "Gz.lq.JP.c1.Uj.gv.lA.ai");
}

#[test]
fn gctc_auto_gen_test_76() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "mE.eG.hJ.hh.SJ.p5.Ya", "mE.eG.hJ.hh.SJ.p5.Ya.t5");
}

#[test]
fn gctc_auto_gen_test_77() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "j3.sr.hE.gM.BL.Ik.qg.6g", "j3.sr.hE.gM.BL.Ik.qg.6g");
}

#[test]
fn gctc_auto_gen_test_78() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "aH", "aH.I8.ju.DM.dl.xM.O8.j9.e4.Mm");
}

#[test]
fn gctc_auto_gen_test_79() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "wm.vE", "wm.vE.mm.EM.eG.rR.vJ.96.BW.nx");
}

#[test]
fn gctc_auto_gen_test_80() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "eZ.1H.Xd.ke.hO", "eZ.1H.Xd.ke.hO.6n.Pi.Cb.Hp.gR");
}

#[test]
fn gctc_auto_gen_test_81() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "kY.Uq.X7.JN.8T.Xm.ch",
        "kY.Uq.X7.JN.8T.Xm.ch.fQ.DK.vO",
    );
}

#[test]
fn gctc_auto_gen_test_82() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "zj.Fw.f1.9X.AN.93.6H.j0",
        "zj.Fw.f1.9X.AN.93.6H.j0.QT.xZ",
    );
}

#[test]
fn gctc_auto_gen_test_83() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "KP.kU.21.YO.oD.1U.tD.sn.yQ",
        "KP.kU.21.YO.oD.1U.tD.sn.yQ.rd",
    );
}

#[test]
fn gctc_auto_gen_test_84() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "If.8J.4r.bk.Pw.Ud.P2.T0.Ch.vx",
        "If.8J.4r.bk.Pw.Ud.P2.T0.Ch.vx",
    );
}

#[test]
fn gctc_auto_gen_test_85() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Aq", "Aq");
}

#[test]
fn gctc_auto_gen_test_86() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "ht", "ht.RD");
}

#[test]
fn gctc_auto_gen_test_87() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "vH.VF", "vH.VF");
}

#[test]
fn gctc_auto_gen_test_88() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "T9", "T9.PD.kP.IO.wX");
}

#[test]
fn gctc_auto_gen_test_89() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "PE.QF", "PE.QF.H2.tB.SU");
}

#[test]
fn gctc_auto_gen_test_90() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "mN.uH.EU", "mN.uH.EU.uv.Jb");
}

#[test]
fn gctc_auto_gen_test_91() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "5H.2f.ho.kh", "5H.2f.ho.kh.o6");
}

#[test]
fn gctc_auto_gen_test_92() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "eI.Iq.Kr.iw.BJ", "eI.Iq.Kr.iw.BJ");
}

#[test]
fn gctc_auto_gen_test_93() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "er", "er.QR.Zt.L4.JK.K8.xS.gJ");
}

#[test]
fn gctc_auto_gen_test_94() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "zE.ZD", "zE.ZD.L7.xx.CI.4r.qL.eB");
}

#[test]
fn gctc_auto_gen_test_95() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "xU.Uz.mF.hJ", "xU.Uz.mF.hJ.sf.Vy.XE.wb");
}

#[test]
fn gctc_auto_gen_test_96() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "rs.J4.JJ.sJ.Ux.VE", "rs.J4.JJ.sJ.Ux.VE.ym.Aw");
}

#[test]
fn gctc_auto_gen_test_97() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Ly.3s.pJ.Bz.w9.8D.yA", "Ly.3s.pJ.Bz.w9.8D.yA.XT");
}

#[test]
fn gctc_auto_gen_test_98() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "dk.Fv.BJ.8b.Hc.VX.cV.1G", "dk.Fv.BJ.8b.Hc.VX.cV.1G");
}

#[test]
fn gctc_auto_gen_test_99() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "SB", "SB.Ha.gM.g3.Cy.SM.GU.Dx.lx.Lz");
}

#[test]
fn gctc_auto_gen_test_100() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "VC.Wf", "VC.Wf.Gj.qe.en.j7.gB.Gp.xE.7i");
}

#[test]
fn gctc_auto_gen_test_101() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "ES.P1.R4.9o.vS", "ES.P1.R4.9o.vS.nB.ku.W7.MM.uk");
}

#[test]
fn gctc_auto_gen_test_102() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "4r.09.PM.rQ.NP.Up.Ml",
        "4r.09.PM.rQ.NP.Up.Ml.rK.Q0.51",
    );
}

#[test]
fn gctc_auto_gen_test_103() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "9u.q4.uP.Sr.Cx.8G.XP.wa",
        "9u.q4.uP.Sr.Cx.8G.XP.wa.pU.O8",
    );
}

#[test]
fn gctc_auto_gen_test_104() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "mw.XG.o1.5F.W3.fE.d1.e3.qE",
        "mw.XG.o1.5F.W3.fE.d1.e3.qE.Br",
    );
}

#[test]
fn gctc_auto_gen_test_105() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "LZ.XV.8T.KF.RQ.cl.iR.NJ.4T.bS",
        "LZ.XV.8T.KF.RQ.cl.iR.NJ.4T.bS",
    );
}

#[test]
fn gctc_auto_gen_test_106() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "ER", "ER");
}

#[test]
fn gctc_auto_gen_test_107() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "bN", "bN.rP");
}

#[test]
fn gctc_auto_gen_test_108() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "nj.7t", "nj.7t");
}

#[test]
fn gctc_auto_gen_test_109() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "XZ", "XZ.cS.nt.65.Dm");
}

#[test]
fn gctc_auto_gen_test_110() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "me.aw", "me.aw.mz.pg.eF");
}

#[test]
fn gctc_auto_gen_test_111() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Mk.7R.xY", "Mk.7R.xY.YO.UU");
}

#[test]
fn gctc_auto_gen_test_112() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "K7.Fb.Sf.9W", "K7.Fb.Sf.9W.LJ");
}

#[test]
fn gctc_auto_gen_test_113() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "YN.hp.4P.Cz.Bi", "YN.hp.4P.Cz.Bi");
}

#[test]
fn gctc_auto_gen_test_114() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "er", "er.la.qt.P6.gA.Y1.hR.si");
}

#[test]
fn gctc_auto_gen_test_115() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "Nv.Ev", "Nv.Ev.HB.h7.Se.QJ.fB.GS");
}

#[test]
fn gctc_auto_gen_test_116() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "yM.ds.QF.bT", "yM.ds.QF.bT.ih.DO.LF.BJ");
}

#[test]
fn gctc_auto_gen_test_117() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "WV.nT.yr.b4.ds.Bg", "WV.nT.yr.b4.ds.Bg.iB.sg");
}

#[test]
fn gctc_auto_gen_test_118() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "da.g7.jG.Jh.qA.Cr.xq", "da.g7.jG.Jh.qA.Cr.xq.Oc");
}

#[test]
fn gctc_auto_gen_test_119() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "OA.St.e0.By.1n.JF.Fb.3S", "OA.St.e0.By.1n.JF.Fb.3S");
}

#[test]
fn gctc_auto_gen_test_120() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "aj", "aj.EU.wC.nM.jh.IG.8Y.xc.8Q.P7");
}

#[test]
fn gctc_auto_gen_test_121() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "8t.N2", "8t.N2.gW.i7.Xg.p7.Q1.R6.lv.DU");
}

#[test]
fn gctc_auto_gen_test_122() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "QK.MO.31.2h.Ex", "QK.MO.31.2h.Ex.9P.iQ.EF.1M.I4");
}

#[test]
fn gctc_auto_gen_test_123() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "zv.Q5.wE.RI.Uw.ez.ES",
        "zv.Q5.wE.RI.Uw.ez.ES.ZS.vq.jW",
    );
}

#[test]
fn gctc_auto_gen_test_124() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "fh.AU.gw.Vg.bN.OI.3v.np",
        "fh.AU.gw.Vg.bN.OI.3v.np.mC.xI",
    );
}

#[test]
fn gctc_auto_gen_test_125() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "3H.Mv.zb.QM.pN.Sk.gI.rP.fE",
        "3H.Mv.zb.QM.pN.Sk.gI.rP.fE.KM",
    );
}

#[test]
fn gctc_auto_gen_test_126() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "mo.cl.zm.Lt.tK.5Z.Wn.Md.w0.8a",
        "mo.cl.zm.Lt.tK.5Z.Wn.Md.w0.8a",
    );
}

#[test]
fn gctc_auto_gen_test_127() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "JS", "JS.LL", vec![String::from("LL")]);
}

#[test]
fn gctc_auto_gen_test_128() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "fy",
        "fy.pm.bR.r1.K1",
        vec![
            String::from("pm"),
            String::from("bR"),
            String::from("r1"),
            String::from("K1"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_129() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "sk.63",
        "sk.63.P2.Uo.BH",
        vec![String::from("P2"), String::from("Uo"), String::from("BH")],
    );
}

#[test]
fn gctc_auto_gen_test_130() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "wl.jF.03",
        "wl.jF.03.ay.hI",
        vec![String::from("ay"), String::from("hI")],
    );
}

#[test]
fn gctc_auto_gen_test_131() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "QE.wN.IN.Ql",
        "QE.wN.IN.Ql.70",
        vec![String::from("70")],
    );
}

#[test]
fn gctc_auto_gen_test_132() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "0q",
        "0q.ge.aD.At.OR.2u.mM.cY",
        vec![
            String::from("ge"),
            String::from("aD"),
            String::from("At"),
            String::from("OR"),
            String::from("2u"),
            String::from("mM"),
            String::from("cY"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_133() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "GB.3y",
        "GB.3y.DK.KU.DD.0O.rK.nV",
        vec![
            String::from("DK"),
            String::from("KU"),
            String::from("DD"),
            String::from("0O"),
            String::from("rK"),
            String::from("nV"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_134() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "7T.Jf.hX.3K",
        "7T.Jf.hX.3K.Ye.8V.83.od",
        vec![
            String::from("Ye"),
            String::from("8V"),
            String::from("83"),
            String::from("od"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_135() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "ll.Tk.cI.8R.Tb.J9",
        "ll.Tk.cI.8R.Tb.J9.Vf.pm",
        vec![String::from("Vf"), String::from("pm")],
    );
}

#[test]
fn gctc_auto_gen_test_136() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Q9.eb.xO.2G.3Q.Hy.1B",
        "Q9.eb.xO.2G.3Q.Hy.1B.TF",
        vec![String::from("TF")],
    );
}

#[test]
fn gctc_auto_gen_test_137() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "61",
        "61.Pj.cq.xf.kR.X4.a2.0m.Hk.us",
        vec![
            String::from("Pj"),
            String::from("cq"),
            String::from("xf"),
            String::from("kR"),
            String::from("X4"),
            String::from("a2"),
            String::from("0m"),
            String::from("Hk"),
            String::from("us"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_138() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "0H.6E",
        "0H.6E.Tn.Fn.Mj.TO.aM.nN.Ib.wO",
        vec![
            String::from("Tn"),
            String::from("Fn"),
            String::from("Mj"),
            String::from("TO"),
            String::from("aM"),
            String::from("nN"),
            String::from("Ib"),
            String::from("wO"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_139() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "fA.xH.iD.OI.Tu",
        "fA.xH.iD.OI.Tu.JP.aV.p6.lO.X2",
        vec![
            String::from("JP"),
            String::from("aV"),
            String::from("p6"),
            String::from("lO"),
            String::from("X2"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_140() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "be.Ov.70.qp.TD.kW.5m",
        "be.Ov.70.qp.TD.kW.5m.6e.Fr.Wn",
        vec![String::from("6e"), String::from("Fr"), String::from("Wn")],
    );
}

#[test]
fn gctc_auto_gen_test_141() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Vp.6l.zz.ER.8D.c8.yd.7U",
        "Vp.6l.zz.ER.8D.c8.yd.7U.yX.RS",
        vec![String::from("yX"), String::from("RS")],
    );
}

#[test]
fn gctc_auto_gen_test_142() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Bj.KN.Wz.Bk.nY.FP.6N.dw.Hq",
        "Bj.KN.Wz.Bk.nY.FP.6N.dw.Hq.0u",
        vec![String::from("0u")],
    );
}

#[test]
fn gctc_auto_gen_test_143() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "tY", "tY.Nf", vec![String::from("Nf")]);
}

#[test]
fn gctc_auto_gen_test_144() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "DM",
        "DM.TM.qf.H1.84",
        vec![
            String::from("TM"),
            String::from("qf"),
            String::from("H1"),
            String::from("84"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_145() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "XR.mg",
        "XR.mg.7F.pn.MD",
        vec![String::from("7F"), String::from("pn"), String::from("MD")],
    );
}

#[test]
fn gctc_auto_gen_test_146() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "UR.ti.ui",
        "UR.ti.ui.wC.eJ",
        vec![String::from("wC"), String::from("eJ")],
    );
}

#[test]
fn gctc_auto_gen_test_147() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "pr.dR.Gc.qJ",
        "pr.dR.Gc.qJ.e0",
        vec![String::from("e0")],
    );
}

#[test]
fn gctc_auto_gen_test_148() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "1B",
        "1B.E2.8I.12.Sd.2V.xf.JT",
        vec![
            String::from("E2"),
            String::from("8I"),
            String::from("12"),
            String::from("Sd"),
            String::from("2V"),
            String::from("xf"),
            String::from("JT"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_149() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Pi.Sj",
        "Pi.Sj.Hn.sl.ze.Bt.NT.OX",
        vec![
            String::from("Hn"),
            String::from("sl"),
            String::from("ze"),
            String::from("Bt"),
            String::from("NT"),
            String::from("OX"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_150() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Nh.MO.Ki.LA",
        "Nh.MO.Ki.LA.b0.2t.P8.Hs",
        vec![
            String::from("b0"),
            String::from("2t"),
            String::from("P8"),
            String::from("Hs"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_151() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "59.ST.Gn.0I.dr.Py",
        "59.ST.Gn.0I.dr.Py.UF.rz",
        vec![String::from("UF"), String::from("rz")],
    );
}

#[test]
fn gctc_auto_gen_test_152() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "SO.KU.B4.9d.Dx.wi.cB",
        "SO.KU.B4.9d.Dx.wi.cB.23",
        vec![String::from("23")],
    );
}

#[test]
fn gctc_auto_gen_test_153() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "4h",
        "4h.0j.Qy.Q8.gR.we.Td.U3.Sk.S0",
        vec![
            String::from("0j"),
            String::from("Qy"),
            String::from("Q8"),
            String::from("gR"),
            String::from("we"),
            String::from("Td"),
            String::from("U3"),
            String::from("Sk"),
            String::from("S0"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_154() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "by.z0",
        "by.z0.VB.mb.OF.Nd.KL.nZ.Ok.oU",
        vec![
            String::from("VB"),
            String::from("mb"),
            String::from("OF"),
            String::from("Nd"),
            String::from("KL"),
            String::from("nZ"),
            String::from("Ok"),
            String::from("oU"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_155() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Dh.I3.QD.8a.cN",
        "Dh.I3.QD.8a.cN.4z.5Q.CM.R7.X1",
        vec![
            String::from("4z"),
            String::from("5Q"),
            String::from("CM"),
            String::from("R7"),
            String::from("X1"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_156() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "dj.aY.7A.M4.uy.Lu.OT",
        "dj.aY.7A.M4.uy.Lu.OT.wj.aM.Zx",
        vec![String::from("wj"), String::from("aM"), String::from("Zx")],
    );
}

#[test]
fn gctc_auto_gen_test_157() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "al.La.XX.gN.rh.iS.gV.Um",
        "al.La.XX.gN.rh.iS.gV.Um.pQ.Pm",
        vec![String::from("pQ"), String::from("Pm")],
    );
}

#[test]
fn gctc_auto_gen_test_158() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "oj.s7.A7.kz.iw.e5.xP.oI.mT",
        "oj.s7.A7.kz.iw.e5.xP.oI.mT.VF",
        vec![String::from("VF")],
    );
}

#[test]
fn gctc_auto_gen_test_159() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "Og", "Og.dy", vec![String::from("dy")]);
}

#[test]
fn gctc_auto_gen_test_160() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "FZ",
        "FZ.S6.xk.hP.bg",
        vec![
            String::from("S6"),
            String::from("xk"),
            String::from("hP"),
            String::from("bg"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_161() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "ZL.WU",
        "ZL.WU.QF.p1.90",
        vec![String::from("QF"), String::from("p1"), String::from("90")],
    );
}

#[test]
fn gctc_auto_gen_test_162() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Xj.Lv.KD",
        "Xj.Lv.KD.k3.td",
        vec![String::from("k3"), String::from("td")],
    );
}

#[test]
fn gctc_auto_gen_test_163() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "h7.cq.Mo.Cq",
        "h7.cq.Mo.Cq.HM",
        vec![String::from("HM")],
    );
}

#[test]
fn gctc_auto_gen_test_164() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "bz",
        "bz.S7.PV.gx.wF.lU.l7.Uw",
        vec![
            String::from("S7"),
            String::from("PV"),
            String::from("gx"),
            String::from("wF"),
            String::from("lU"),
            String::from("l7"),
            String::from("Uw"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_165() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "F1.pk",
        "F1.pk.YL.M1.VN.Vj.VE.nE",
        vec![
            String::from("YL"),
            String::from("M1"),
            String::from("VN"),
            String::from("Vj"),
            String::from("VE"),
            String::from("nE"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_166() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "yQ.mK.Sr.O8",
        "yQ.mK.Sr.O8.uM.QI.pf.SL",
        vec![
            String::from("uM"),
            String::from("QI"),
            String::from("pf"),
            String::from("SL"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_167() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Eb.hz.ui.50.oi.r8",
        "Eb.hz.ui.50.oi.r8.QS.p3",
        vec![String::from("QS"), String::from("p3")],
    );
}

#[test]
fn gctc_auto_gen_test_168() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "M8.yU.Eo.Rd.Ee.8f.EQ",
        "M8.yU.Eo.Rd.Ee.8f.EQ.Tf",
        vec![String::from("Tf")],
    );
}

#[test]
fn gctc_auto_gen_test_169() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Fc",
        "Fc.ny.Xm.VU.3t.Wz.1A.Q9.AP.1E",
        vec![
            String::from("ny"),
            String::from("Xm"),
            String::from("VU"),
            String::from("3t"),
            String::from("Wz"),
            String::from("1A"),
            String::from("Q9"),
            String::from("AP"),
            String::from("1E"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_170() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "V2.EK",
        "V2.EK.dQ.Ps.Di.bP.Hi.FW.Kx.q4",
        vec![
            String::from("dQ"),
            String::from("Ps"),
            String::from("Di"),
            String::from("bP"),
            String::from("Hi"),
            String::from("FW"),
            String::from("Kx"),
            String::from("q4"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_171() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "EL.AE.aa.Q6.fY",
        "EL.AE.aa.Q6.fY.gN.iL.wN.CZ.v7",
        vec![
            String::from("gN"),
            String::from("iL"),
            String::from("wN"),
            String::from("CZ"),
            String::from("v7"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_172() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "ik.53.J9.Hv.QI.X8.TM",
        "ik.53.J9.Hv.QI.X8.TM.y1.ok.qB",
        vec![String::from("y1"), String::from("ok"), String::from("qB")],
    );
}

#[test]
fn gctc_auto_gen_test_173() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Je.CB.h0.ms.ZG.cI.F2.uM",
        "Je.CB.h0.ms.ZG.cI.F2.uM.EP.lt",
        vec![String::from("EP"), String::from("lt")],
    );
}

#[test]
fn gctc_auto_gen_test_174() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "HO.Xg.7V.aL.VE.fr.DW.1X.G0",
        "HO.Xg.7V.aL.VE.fr.DW.1X.G0.oM",
        vec![String::from("oM")],
    );
}

#[test]
fn gctc_auto_gen_test_175() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "he", "he.pw", vec![String::from("pw")]);
}

#[test]
fn gctc_auto_gen_test_176() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Ae",
        "Ae.r2.9V.6i.Jn",
        vec![
            String::from("r2"),
            String::from("9V"),
            String::from("6i"),
            String::from("Jn"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_177() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "G5.cK",
        "G5.cK.LM.h8.SE",
        vec![String::from("LM"), String::from("h8"), String::from("SE")],
    );
}

#[test]
fn gctc_auto_gen_test_178() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "3c.k6.Nk",
        "3c.k6.Nk.Ea.vA",
        vec![String::from("Ea"), String::from("vA")],
    );
}

#[test]
fn gctc_auto_gen_test_179() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "VI.lW.ms.l6",
        "VI.lW.ms.l6.S0",
        vec![String::from("S0")],
    );
}

#[test]
fn gctc_auto_gen_test_180() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Cj",
        "Cj.nJ.Jx.Eg.zP.hQ.oP.MV",
        vec![
            String::from("nJ"),
            String::from("Jx"),
            String::from("Eg"),
            String::from("zP"),
            String::from("hQ"),
            String::from("oP"),
            String::from("MV"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_181() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "xP.Y7",
        "xP.Y7.uw.eJ.kW.K6.7W.N1",
        vec![
            String::from("uw"),
            String::from("eJ"),
            String::from("kW"),
            String::from("K6"),
            String::from("7W"),
            String::from("N1"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_182() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "qT.Po.5O.n8",
        "qT.Po.5O.n8.3E.L6.A8.3B",
        vec![
            String::from("3E"),
            String::from("L6"),
            String::from("A8"),
            String::from("3B"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_183() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "0C.Rl.7p.AS.9Y.gT",
        "0C.Rl.7p.AS.9Y.gT.e4.wN",
        vec![String::from("e4"), String::from("wN")],
    );
}

#[test]
fn gctc_auto_gen_test_184() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "DP.vd.bM.0l.Nj.uT.Vp",
        "DP.vd.bM.0l.Nj.uT.Vp.jf",
        vec![String::from("jf")],
    );
}

#[test]
fn gctc_auto_gen_test_185() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "tD",
        "tD.tP.Qb.pR.Z2.lr.sP.kx.wc.U2",
        vec![
            String::from("tP"),
            String::from("Qb"),
            String::from("pR"),
            String::from("Z2"),
            String::from("lr"),
            String::from("sP"),
            String::from("kx"),
            String::from("wc"),
            String::from("U2"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_186() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "u4.vL",
        "u4.vL.zr.xB.Ea.RY.Di.Jq.y7.aa",
        vec![
            String::from("zr"),
            String::from("xB"),
            String::from("Ea"),
            String::from("RY"),
            String::from("Di"),
            String::from("Jq"),
            String::from("y7"),
            String::from("aa"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_187() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Ww.gY.nI.4K.C5",
        "Ww.gY.nI.4K.C5.zI.sx.Hu.Ko.aE",
        vec![
            String::from("zI"),
            String::from("sx"),
            String::from("Hu"),
            String::from("Ko"),
            String::from("aE"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_188() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Hw.rG.aX.CQ.ML.WL.VJ",
        "Hw.rG.aX.CQ.ML.WL.VJ.Em.vL.1v",
        vec![String::from("Em"), String::from("vL"), String::from("1v")],
    );
}

#[test]
fn gctc_auto_gen_test_189() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "jl.Mc.tb.4v.ii.rW.bt.qV",
        "jl.Mc.tb.4v.ii.rW.bt.qV.ta.Yi",
        vec![String::from("ta"), String::from("Yi")],
    );
}

#[test]
fn gctc_auto_gen_test_190() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "y2.nP.lA.2y.mT.0l.yk.hu.vN",
        "y2.nP.lA.2y.mT.0l.yk.hu.vN.tf",
        vec![String::from("tf")],
    );
}

#[test]
fn gctc_auto_gen_test_191() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "Qg", "Qg.hz", vec![String::from("hz")]);
}

#[test]
fn gctc_auto_gen_test_192() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "rb",
        "rb.XQ.nt.61.Ax",
        vec![
            String::from("XQ"),
            String::from("nt"),
            String::from("61"),
            String::from("Ax"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_193() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "EM.Zs",
        "EM.Zs.fK.eT.Kj",
        vec![String::from("fK"), String::from("eT"), String::from("Kj")],
    );
}

#[test]
fn gctc_auto_gen_test_194() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "X9.br.hJ",
        "X9.br.hJ.uP.95",
        vec![String::from("uP"), String::from("95")],
    );
}

#[test]
fn gctc_auto_gen_test_195() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "ID.wb.cm.57",
        "ID.wb.cm.57.mS",
        vec![String::from("mS")],
    );
}

#[test]
fn gctc_auto_gen_test_196() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "it",
        "it.mV.C7.gB.jp.FY.Mx.t4",
        vec![
            String::from("mV"),
            String::from("C7"),
            String::from("gB"),
            String::from("jp"),
            String::from("FY"),
            String::from("Mx"),
            String::from("t4"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_197() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "oS.PK",
        "oS.PK.pQ.4k.Is.XW.3r.Yc",
        vec![
            String::from("pQ"),
            String::from("4k"),
            String::from("Is"),
            String::from("XW"),
            String::from("3r"),
            String::from("Yc"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_198() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "JI.BZ.p8.G9",
        "JI.BZ.p8.G9.Tx.r5.KT.Y7",
        vec![
            String::from("Tx"),
            String::from("r5"),
            String::from("KT"),
            String::from("Y7"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_199() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Cg.w1.b6.Go.0K.Rl",
        "Cg.w1.b6.Go.0K.Rl.Nv.0Z",
        vec![String::from("Nv"), String::from("0Z")],
    );
}

#[test]
fn gctc_auto_gen_test_200() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "4S.rg.kd.sA.lT.et.3z",
        "4S.rg.kd.sA.lT.et.3z.L2",
        vec![String::from("L2")],
    );
}

#[test]
fn gctc_auto_gen_test_201() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "HU",
        "HU.lZ.9Z.q6.cY.5f.Hf.KO.nL.50",
        vec![
            String::from("lZ"),
            String::from("9Z"),
            String::from("q6"),
            String::from("cY"),
            String::from("5f"),
            String::from("Hf"),
            String::from("KO"),
            String::from("nL"),
            String::from("50"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_202() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Vq.JF",
        "Vq.JF.1P.3U.9y.jg.RY.W0.No.2o",
        vec![
            String::from("1P"),
            String::from("3U"),
            String::from("9y"),
            String::from("jg"),
            String::from("RY"),
            String::from("W0"),
            String::from("No"),
            String::from("2o"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_203() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "YL.DK.zB.mq.PM",
        "YL.DK.zB.mq.PM.ik.mb.Vo.5l.nb",
        vec![
            String::from("ik"),
            String::from("mb"),
            String::from("Vo"),
            String::from("5l"),
            String::from("nb"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_204() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "l3.Ne.Uz.8z.lg.UQ.pR",
        "l3.Ne.Uz.8z.lg.UQ.pR.we.xc.y1",
        vec![String::from("we"), String::from("xc"), String::from("y1")],
    );
}

#[test]
fn gctc_auto_gen_test_205() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "ix.3w.b5.p5.OO.qP.7H.Ai",
        "ix.3w.b5.p5.OO.qP.7H.Ai.SC.0w",
        vec![String::from("SC"), String::from("0w")],
    );
}

#[test]
fn gctc_auto_gen_test_206() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "7Z.Jr.uf.6m.6q.aK.Zm.8v.rA",
        "7Z.Jr.uf.6m.6q.aK.Zm.8v.rA.xQ",
        vec![String::from("xQ")],
    );
}

#[test]
fn gctc_auto_gen_test_207() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "as", "as.C5", vec![String::from("C5")]);
}

#[test]
fn gctc_auto_gen_test_208() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "5G",
        "5G.eL.hH.J9.yq",
        vec![
            String::from("eL"),
            String::from("hH"),
            String::from("J9"),
            String::from("yq"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_209() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "eZ.Ys",
        "eZ.Ys.0i.pY.Ga",
        vec![String::from("0i"), String::from("pY"), String::from("Ga")],
    );
}

#[test]
fn gctc_auto_gen_test_210() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "cJ.Ih.ol",
        "cJ.Ih.ol.l9.qJ",
        vec![String::from("l9"), String::from("qJ")],
    );
}

#[test]
fn gctc_auto_gen_test_211() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Ml.vg.Nw.xx",
        "Ml.vg.Nw.xx.Z4",
        vec![String::from("Z4")],
    );
}

#[test]
fn gctc_auto_gen_test_212() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "Mu",
        "Mu.L9.9y.HT.Gv.kn.M3.Qo",
        vec![
            String::from("L9"),
            String::from("9y"),
            String::from("HT"),
            String::from("Gv"),
            String::from("kn"),
            String::from("M3"),
            String::from("Qo"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_213() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "uR.Vx",
        "uR.Vx.Rl.gI.Zm.ZJ.mw.fs",
        vec![
            String::from("Rl"),
            String::from("gI"),
            String::from("Zm"),
            String::from("ZJ"),
            String::from("mw"),
            String::from("fs"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_214() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "DZ.4g.dm.Ir",
        "DZ.4g.dm.Ir.o2.tY.jY.jg",
        vec![
            String::from("o2"),
            String::from("tY"),
            String::from("jY"),
            String::from("jg"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_215() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "HC.aj.py.Np.NO.Tc",
        "HC.aj.py.Np.NO.Tc.TF.Wr",
        vec![String::from("TF"), String::from("Wr")],
    );
}

#[test]
fn gctc_auto_gen_test_216() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "RX.U7.Vo.Cr.xh.TM.Pq",
        "RX.U7.Vo.Cr.xh.TM.Pq.o6",
        vec![String::from("o6")],
    );
}

#[test]
fn gctc_auto_gen_test_217() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "VQ",
        "VQ.3z.Z0.df.95.xJ.8W.Vg.Nm.56",
        vec![
            String::from("3z"),
            String::from("Z0"),
            String::from("df"),
            String::from("95"),
            String::from("xJ"),
            String::from("8W"),
            String::from("Vg"),
            String::from("Nm"),
            String::from("56"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_218() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "G7.VP",
        "G7.VP.Hx.C4.DK.o8.gx.mI.wi.We",
        vec![
            String::from("Hx"),
            String::from("C4"),
            String::from("DK"),
            String::from("o8"),
            String::from("gx"),
            String::from("mI"),
            String::from("wi"),
            String::from("We"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_219() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "4e.l3.He.3e.hf",
        "4e.l3.He.3e.hf.2Y.jd.Pi.M0.Iu",
        vec![
            String::from("2Y"),
            String::from("jd"),
            String::from("Pi"),
            String::from("M0"),
            String::from("Iu"),
        ],
    );
}

#[test]
fn gctc_auto_gen_test_220() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "KN.pW.0J.SO.IW.XO.AA",
        "KN.pW.0J.SO.IW.XO.AA.n7.Sc.Un",
        vec![String::from("n7"), String::from("Sc"), String::from("Un")],
    );
}

#[test]
fn gctc_auto_gen_test_221() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "ys.1U.BB.JR.D3.Tk.Ej.YS",
        "ys.1U.BB.JR.D3.Tk.Ej.YS.Wb.YD",
        vec![String::from("Wb"), String::from("YD")],
    );
}

#[test]
fn gctc_auto_gen_test_222() {
    const PARTITION_SIZE: usize = 10;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "gd.Od.oC.Bv.3E.NS.NM.c1.aR",
        "gd.Od.oC.Bv.3E.NS.NM.c1.aR.a8",
        vec![String::from("a8")],
    );
}
