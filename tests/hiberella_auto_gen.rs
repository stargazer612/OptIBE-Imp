mod common;
pub use common::*;

use ibe_schemes::idealized::hiberella::Hiberella;

#[test]
fn hiberella_auto_gen_test_1() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "p9", "p9");
}

#[test]
fn hiberella_auto_gen_test_2() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "HY", "HY.nj");
}

#[test]
fn hiberella_auto_gen_test_3() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "in.cP", "in.cP");
}

#[test]
fn hiberella_auto_gen_test_4() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "NA", "NA.d3.aL");
}

#[test]
fn hiberella_auto_gen_test_5() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "MW.Ot", "MW.Ot.Lk");
}

#[test]
fn hiberella_auto_gen_test_6() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "ek.UL.27", "ek.UL.27");
}

#[test]
fn hiberella_auto_gen_test_7() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "iE", "iE.1t.eg.AV");
}

#[test]
fn hiberella_auto_gen_test_8() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "NB.CE", "NB.CE.G4.4i");
}

#[test]
fn hiberella_auto_gen_test_9() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "ag.9W.XK", "ag.9W.XK.lU");
}

#[test]
fn hiberella_auto_gen_test_10() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "iC.cL.Fr.Y2", "iC.cL.Fr.Y2");
}

#[test]
fn hiberella_auto_gen_test_11() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Xj", "Xj.nT.yE.OI.tY");
}

#[test]
fn hiberella_auto_gen_test_12() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Rq.7q", "Rq.7q.KO.TV.Fa");
}

#[test]
fn hiberella_auto_gen_test_13() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "0I.y2.en", "0I.y2.en.Wp.Ot");
}

#[test]
fn hiberella_auto_gen_test_14() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "kZ.yJ.kv.tQ", "kZ.yJ.kv.tQ.36");
}

#[test]
fn hiberella_auto_gen_test_15() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "2S.4P.hs.HJ.tS", "2S.4P.hs.HJ.tS");
}

#[test]
fn hiberella_auto_gen_test_16() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "2F", "2F.DD.vG.Iw.SD.m8");
}

#[test]
fn hiberella_auto_gen_test_17() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "9w.j7", "9w.j7.a4.Bv.cf.oi");
}

#[test]
fn hiberella_auto_gen_test_18() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "V8.p1.wd", "V8.p1.wd.Ko.d9.ur");
}

#[test]
fn hiberella_auto_gen_test_19() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "7V.2e.u8.Y5", "7V.2e.u8.Y5.r5.At");
}

#[test]
fn hiberella_auto_gen_test_20() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "9a.C6.tx.QR.hJ", "9a.C6.tx.QR.hJ.ki");
}

#[test]
fn hiberella_auto_gen_test_21() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "i3.Rv.z0.mg.Wb.3X", "i3.Rv.z0.mg.Wb.3X");
}

#[test]
fn hiberella_auto_gen_test_22() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "gD", "gD.Ay.cc.Yh.Nd.hp.uL");
}

#[test]
fn hiberella_auto_gen_test_23() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "yw.cn", "yw.cn.NK.1C.3H.IV.b4");
}

#[test]
fn hiberella_auto_gen_test_24() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "P2.Wg.A9", "P2.Wg.A9.FL.Vk.3V.3r");
}

#[test]
fn hiberella_auto_gen_test_25() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "m0.KY.Wj.jz", "m0.KY.Wj.jz.eB.7Z.4M");
}

#[test]
fn hiberella_auto_gen_test_26() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "1K.OR.uJ.YQ.3T", "1K.OR.uJ.YQ.3T.Ho.lj");
}

#[test]
fn hiberella_auto_gen_test_27() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "62.6g.Cu.Q6.IC.Ar", "62.6g.Cu.Q6.IC.Ar.Mm");
}

#[test]
fn hiberella_auto_gen_test_28() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "NX.l3.mK.MH.ue.bp.GE", "NX.l3.mK.MH.ue.bp.GE");
}

#[test]
fn hiberella_auto_gen_test_29() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "60", "60.m7.86.zb.2g.RL.1o.Hk");
}

#[test]
fn hiberella_auto_gen_test_30() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "R0.BY", "R0.BY.9k.qV.yn.7Z.Hv.Ey");
}

#[test]
fn hiberella_auto_gen_test_31() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "BZ.5Y.IW", "BZ.5Y.IW.rV.yM.dn.UL.bJ");
}

#[test]
fn hiberella_auto_gen_test_32() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "WE.MK.mn.k3", "WE.MK.mn.k3.YT.Qk.Jp.Px");
}

#[test]
fn hiberella_auto_gen_test_33() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "H2.Wu.0p.Cn.Gl", "H2.Wu.0p.Cn.Gl.ez.u8.ys");
}

#[test]
fn hiberella_auto_gen_test_34() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "ax.lM.Lg.ho.qW.4W", "ax.lM.Lg.ho.qW.4W.vE.NN");
}

#[test]
fn hiberella_auto_gen_test_35() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "D5.XJ.aC.bp.MG.0O.jV", "D5.XJ.aC.bp.MG.0O.jV.a1");
}

#[test]
fn hiberella_auto_gen_test_36() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "7n.hU.WQ.uK.Wf.sM.Dc.QU", "7n.hU.WQ.uK.Wf.sM.Dc.QU");
}

#[test]
fn hiberella_auto_gen_test_37() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "hb", "hb.0Z.39.r3.O0.Ki.F8.s7.g3");
}

#[test]
fn hiberella_auto_gen_test_38() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "2r.Nz", "2r.Nz.Nl.PD.TD.Jt.2i.XJ.Cg");
}

#[test]
fn hiberella_auto_gen_test_39() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "hD.MG.Q7", "hD.MG.Q7.ci.kI.bK.ZZ.Ki.BA");
}

#[test]
fn hiberella_auto_gen_test_40() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "v8.ht.hV.EY", "v8.ht.hV.EY.rL.d2.J4.BR.q9");
}

#[test]
fn hiberella_auto_gen_test_41() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "ZG.yS.A0.Xq.SF", "ZG.yS.A0.Xq.SF.uQ.DS.OH.a4");
}

#[test]
fn hiberella_auto_gen_test_42() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "cC.op.yu.Vu.Nf.zW", "cC.op.yu.Vu.Nf.zW.gx.ek.PO");
}

#[test]
fn hiberella_auto_gen_test_43() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Cs.3M.qg.jE.1N.Pp.VW", "Cs.3M.qg.jE.1N.Pp.VW.gU.tg");
}

#[test]
fn hiberella_auto_gen_test_44() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "gz.Up.CQ.T8.p7.7z.uA.r1", "gz.Up.CQ.T8.p7.7z.uA.r1.LV");
}

#[test]
fn hiberella_auto_gen_test_45() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "b2.Oy.HM.DU.3n.Mr.hI.GG.nS", "b2.Oy.HM.DU.3n.Mr.hI.GG.nS");
}

#[test]
fn hiberella_auto_gen_test_46() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "uN", "uN.oA.Qq.pC.hN.uF.T5.kA.Q0.W7");
}

#[test]
fn hiberella_auto_gen_test_47() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "EH.c1", "EH.c1.66.S2.ty.Ya.BJ.zr.hB.KF");
}

#[test]
fn hiberella_auto_gen_test_48() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "BC.2c.5l", "BC.2c.5l.BZ.u2.MQ.3P.kj.eG.LK");
}

#[test]
fn hiberella_auto_gen_test_49() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "f7.ok.j9.2D", "f7.ok.j9.2D.4Z.16.MJ.gq.qn.LG");
}

#[test]
fn hiberella_auto_gen_test_50() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "ny.r7.TU.v6.aA", "ny.r7.TU.v6.aA.73.mZ.mb.Gt.6M");
}

#[test]
fn hiberella_auto_gen_test_51() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Yk.93.3m.Sz.Gn.BV", "Yk.93.3m.Sz.Gn.BV.fT.dm.Ek.Xy");
}

#[test]
fn hiberella_auto_gen_test_52() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "gi.fs.tq.Vc.lu.mb.aO", "gi.fs.tq.Vc.lu.mb.aO.BP.XI.JW");
}

#[test]
fn hiberella_auto_gen_test_53() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "nA.or.yi.Y0.5B.3Y.VD.Ql", "nA.or.yi.Y0.5B.3Y.VD.Ql.3D.PR");
}

#[test]
fn hiberella_auto_gen_test_54() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "RT.am.TR.mO.Re.aK.SV.n6.jv", "RT.am.TR.mO.Re.aK.SV.n6.jv.D3");
}

#[test]
fn hiberella_auto_gen_test_55() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "XH.Fx.Ct.gK.6y.XV.oq.jS.cE.nS", "XH.Fx.Ct.gK.6y.XV.oq.jS.cE.nS");
}

#[test]
fn hiberella_auto_gen_test_56() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "jC", "jC.8t.ri.CB.iL.mj.Ey.4j.ee.Rg.sL");
}

#[test]
fn hiberella_auto_gen_test_57() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "v0.dN", "v0.dN.Co.my.y7.6T.Wp.Vi.vB.T5.IJ");
}

#[test]
fn hiberella_auto_gen_test_58() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "iJ.uh.03", "iJ.uh.03.uY.hc.Ec.Ce.SO.Yn.bD.m4");
}

#[test]
fn hiberella_auto_gen_test_59() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "GN.Vm.ey.Mz", "GN.Vm.ey.Mz.se.e2.Jk.Lr.fs.9O.Tj");
}

#[test]
fn hiberella_auto_gen_test_60() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Tx.8E.Ts.Gq.Sd", "Tx.8E.Ts.Gq.Sd.5a.Xa.w7.lC.2D.zM");
}

#[test]
fn hiberella_auto_gen_test_61() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "sB.uO.Na.tp.6G.EO", "sB.uO.Na.tp.6G.EO.iT.nw.AG.2O.3c");
}

#[test]
fn hiberella_auto_gen_test_62() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "R5.mC.zS.y9.CQ.Ed.uc", "R5.mC.zS.y9.CQ.Ed.uc.C3.ul.v4.o8");
}

#[test]
fn hiberella_auto_gen_test_63() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "pr.Qq.oH.ID.Ps.Lx.QO.TP", "pr.Qq.oH.ID.Ps.Lx.QO.TP.J8.1W.th");
}

#[test]
fn hiberella_auto_gen_test_64() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "6e.b0.vL.KQ.Bm.UR.2U.ve.Wu", "6e.b0.vL.KQ.Bm.UR.2U.ve.Wu.VV.qH");
}

#[test]
fn hiberella_auto_gen_test_65() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "2g.Pp.pG.7C.UN.Re.VA.Qe.XS.2w", "2g.Pp.pG.7C.UN.Re.VA.Qe.XS.2w.pj");
}

#[test]
fn hiberella_auto_gen_test_66() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "fo.Qq.Uh.PV.jZ.li.hc.wY.C4.Rh.p2", "fo.Qq.Uh.PV.jZ.li.hc.wY.C4.Rh.p2");
}

#[test]
fn hiberella_auto_gen_test_67() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Xt", "Xt.bY.XO.j8.Zq.Mc.xJ.QX.EP.BN.LY.zs");
}

#[test]
fn hiberella_auto_gen_test_68() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "xZ.Uk", "xZ.Uk.IP.h5.ER.VA.fq.Zg.Mg.5v.QK.9Q");
}

#[test]
fn hiberella_auto_gen_test_69() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "jU.VQ.DU", "jU.VQ.DU.pF.dw.WU.nI.IQ.R9.e0.71.Cl");
}

#[test]
fn hiberella_auto_gen_test_70() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "as.DB.X9.Sf", "as.DB.X9.Sf.4S.jr.FY.lB.sW.mD.pc.yW");
}

#[test]
fn hiberella_auto_gen_test_71() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "xO.uj.Fu.9z.TS", "xO.uj.Fu.9z.TS.DG.LA.Y1.DU.qs.Ub.yh");
}

#[test]
fn hiberella_auto_gen_test_72() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "na.PU.FW.8l.jv.b9", "na.PU.FW.8l.jv.b9.lM.iH.de.yL.35.9X");
}

#[test]
fn hiberella_auto_gen_test_73() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Za.Ep.NZ.rw.M8.Y2.gN", "Za.Ep.NZ.rw.M8.Y2.gN.hE.wh.ZN.oV.w1");
}

#[test]
fn hiberella_auto_gen_test_74() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Wl.hE.fe.S0.cR.Oc.Q3.kh", "Wl.hE.fe.S0.cR.Oc.Q3.kh.Cm.0J.lH.pc");
}

#[test]
fn hiberella_auto_gen_test_75() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "hG.VS.c4.bm.xX.yf.gB.zc.Sw", "hG.VS.c4.bm.xX.yf.gB.zc.Sw.dR.kT.Ca");
}

#[test]
fn hiberella_auto_gen_test_76() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "wi.Z7.mo.KN.HC.l2.OL.yQ.rj.QK", "wi.Z7.mo.KN.HC.l2.OL.yQ.rj.QK.eh.BL");
}

#[test]
fn hiberella_auto_gen_test_77() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "3T.uC.VN.Af.Go.Q9.c1.8a.KQ.dO.ip", "3T.uC.VN.Af.Go.Q9.c1.8a.KQ.dO.ip.2h");
}

#[test]
fn hiberella_auto_gen_test_78() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "ON.bD.uj.Du.wF.1Z.O5.Hs.0Z.MV.AP.3Y", "ON.bD.uj.Du.wF.1Z.O5.Hs.0Z.MV.AP.3Y");
}

#[test]
fn hiberella_auto_gen_test_79() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "dW", "dW.Ns.TH.hf.RM.UM.TK.bM.fH.6K.zl.AP.kH");
}

#[test]
fn hiberella_auto_gen_test_80() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "yV.GK", "yV.GK.EJ.Fo.J7.ZI.rm.lt.Gl.je.TA.2P.bB");
}

#[test]
fn hiberella_auto_gen_test_81() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "VB.xM.V2", "VB.xM.V2.5i.b9.pn.HP.Gh.O2.EG.xF.Zy.Fs");
}

#[test]
fn hiberella_auto_gen_test_82() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "yY.Vm.Sq.UJ", "yY.Vm.Sq.UJ.Ik.4S.BE.2E.sA.m4.EQ.eP.0X");
}

#[test]
fn hiberella_auto_gen_test_83() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "KR.BK.qD.CX.GK", "KR.BK.qD.CX.GK.Jj.Ka.U6.Hf.Uv.5T.TE.Uv");
}

#[test]
fn hiberella_auto_gen_test_84() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "TH.mL.8V.h1.lQ.al", "TH.mL.8V.h1.lQ.al.MD.AL.5x.qr.2S.YQ.Z2");
}

#[test]
fn hiberella_auto_gen_test_85() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Jk.p7.d9.Iw.Rh.TQ.g1", "Jk.p7.d9.Iw.Rh.TQ.g1.Kk.38.br.Ej.At.QS");
}

#[test]
fn hiberella_auto_gen_test_86() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "RY.QM.bf.Cl.HZ.GY.j4.rw", "RY.QM.bf.Cl.HZ.GY.j4.rw.nV.nh.fr.u6.M2");
}

#[test]
fn hiberella_auto_gen_test_87() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "oj.73.uu.BG.q5.Me.nR.WC.0S", "oj.73.uu.BG.q5.Me.nR.WC.0S.KK.s1.aJ.no");
}

#[test]
fn hiberella_auto_gen_test_88() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "4i.KP.Xd.Jj.GU.5P.eB.eb.im.ja", "4i.KP.Xd.Jj.GU.5P.eB.eb.im.ja.fk.PZ.WL");
}

#[test]
fn hiberella_auto_gen_test_89() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "ZX.Ot.3P.F5.BC.vM.5d.z1.G5.Mb.Oj", "ZX.Ot.3P.F5.BC.vM.5d.z1.G5.Mb.Oj.aW.rd");
}

#[test]
fn hiberella_auto_gen_test_90() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Mf.qv.cR.Fr.TP.PS.F1.88.1H.l7.Zu.G4", "Mf.qv.cR.Fr.TP.PS.F1.88.1H.l7.Zu.G4.hd");
}

#[test]
fn hiberella_auto_gen_test_91() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "na.gK.OI.Zg.kf.zq.af.g7.5T.ys.9U.mW.M3", "na.gK.OI.Zg.kf.zq.af.g7.5T.ys.9U.mW.M3");
}

#[test]
fn hiberella_auto_gen_test_92() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "jL", "jL.Jw.jp.7e.2P.oT.d2.xr.8M.yY.Jb.rQ.Kg.3X");
}

#[test]
fn hiberella_auto_gen_test_93() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Sm.DI", "Sm.DI.iK.lo.by.OC.7B.fi.Qr.8w.Vl.TD.bD.6M");
}

#[test]
fn hiberella_auto_gen_test_94() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "mQ.z0.5v", "mQ.z0.5v.Hc.BU.GH.FF.hO.IK.tP.sF.Xz.aL.LJ");
}

#[test]
fn hiberella_auto_gen_test_95() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "LU.tU.It.Tu", "LU.tU.It.Tu.dl.dZ.Ix.Ma.PP.Jj.gq.Fn.qv.GS");
}

#[test]
fn hiberella_auto_gen_test_96() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "HY.VZ.vW.mV.Xm", "HY.VZ.vW.mV.Xm.vu.Oo.jb.Wg.YH.rU.Ni.wR.YK");
}

#[test]
fn hiberella_auto_gen_test_97() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "rN.pJ.3C.HZ.AY.s8", "rN.pJ.3C.HZ.AY.s8.Le.rB.m2.rM.Kk.Se.m3.KB");
}

#[test]
fn hiberella_auto_gen_test_98() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "hw.7q.tb.Sg.Ds.xU.0G", "hw.7q.tb.Sg.Ds.xU.0G.qG.JX.kO.AE.eK.Ap.6h");
}

#[test]
fn hiberella_auto_gen_test_99() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "o2.iq.wE.iH.5f.07.9p.iV", "o2.iq.wE.iH.5f.07.9p.iV.Dn.zF.gt.ZG.mX.m5");
}

#[test]
fn hiberella_auto_gen_test_100() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "U5.Tl.6h.VS.IV.gs.uI.wy.lN", "U5.Tl.6h.VS.IV.gs.uI.wy.lN.Iw.U0.AY.cl.O4");
}

#[test]
fn hiberella_auto_gen_test_101() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "1R.yK.9O.bh.YP.VR.mL.KL.BE.Ox", "1R.yK.9O.bh.YP.VR.mL.KL.BE.Ox.tK.DW.VX.Xr");
}

#[test]
fn hiberella_auto_gen_test_102() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "T5.iI.kc.w2.Gy.hq.xs.CD.fl.cs.tS", "T5.iI.kc.w2.Gy.hq.xs.CD.fl.cs.tS.KI.aj.31");
}

#[test]
fn hiberella_auto_gen_test_103() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "c6.SJ.mB.75.S5.kl.uV.3w.jS.zU.F7.C1", "c6.SJ.mB.75.S5.kl.uV.3w.jS.zU.F7.C1.cI.h9");
}

#[test]
fn hiberella_auto_gen_test_104() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "n8.ES.Sg.xm.ZO.Ea.gn.yr.em.pV.JX.CD.vW", "n8.ES.Sg.xm.ZO.Ea.gn.yr.em.pV.JX.CD.vW.Vm");
}

#[test]
fn hiberella_auto_gen_test_105() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "zY.YZ.so.Gy.ug.hR.Dm.Tt.3B.OH.Tl.4F.7I.eO", "zY.YZ.so.Gy.ug.hR.Dm.Tt.3B.OH.Tl.4F.7I.eO");
}

#[test]
fn hiberella_auto_gen_test_106() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "YS", "YS.FQ.98.No.ws.l4.qJ.DM.tU.TK.fg.4N.v8.5O.OV");
}

#[test]
fn hiberella_auto_gen_test_107() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Gi.K0", "Gi.K0.NA.Uw.qR.jI.Ea.fi.SU.Ql.ky.zE.hC.Bz.R4");
}

#[test]
fn hiberella_auto_gen_test_108() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "4y.dP.HL", "4y.dP.HL.GK.CV.R9.cK.EC.4w.BJ.dB.He.3D.q9.xi");
}

#[test]
fn hiberella_auto_gen_test_109() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "5E.cs.x0.gR", "5E.cs.x0.gR.hF.VI.oP.q7.qH.n0.3R.vS.Z2.dT.A2");
}

#[test]
fn hiberella_auto_gen_test_110() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "4B.3z.IN.BQ.fj", "4B.3z.IN.BQ.fj.bn.pc.RW.0I.RC.2p.wu.0R.0u.HF");
}

#[test]
fn hiberella_auto_gen_test_111() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "J8.H8.QN.oW.si.W1", "J8.H8.QN.oW.si.W1.No.vO.c2.lr.oW.KR.4W.Gh.p3");
}

#[test]
fn hiberella_auto_gen_test_112() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "9y.9E.Yj.Pn.lY.Rs.VI", "9y.9E.Yj.Pn.lY.Rs.VI.E2.Ne.E7.On.ek.cj.wr.nZ");
}

#[test]
fn hiberella_auto_gen_test_113() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "EI.qO.e5.8S.8i.Ac.nT.eN", "EI.qO.e5.8S.8i.Ac.nT.eN.wK.mF.WV.JQ.v6.tO.gF");
}

#[test]
fn hiberella_auto_gen_test_114() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "xk.7c.Uz.vS.XD.22.yb.xX.U1", "xk.7c.Uz.vS.XD.22.yb.xX.U1.qg.TX.mZ.71.b3.Cv");
}

#[test]
fn hiberella_auto_gen_test_115() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "MJ.c8.vQ.HR.so.as.nQ.AB.gx.3u", "MJ.c8.vQ.HR.so.as.nQ.AB.gx.3u.Qt.Hk.p2.DP.qk");
}

#[test]
fn hiberella_auto_gen_test_116() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "m7.aT.wH.Ka.Gn.XG.YO.EG.2v.Yy.Jh", "m7.aT.wH.Ka.Gn.XG.YO.EG.2v.Yy.Jh.iQ.k1.0b.me");
}

#[test]
fn hiberella_auto_gen_test_117() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "6m.3Q.iT.zj.4s.DC.jl.cz.Fh.f3.xe.60", "6m.3Q.iT.zj.4s.DC.jl.cz.Fh.f3.xe.60.dc.cx.Sj");
}

#[test]
fn hiberella_auto_gen_test_118() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "SE.yx.Nn.if.Gb.i8.k4.CH.9s.Mi.rF.U6.Bi", "SE.yx.Nn.if.Gb.i8.k4.CH.9s.Mi.rF.U6.Bi.Jr.Cy");
}

#[test]
fn hiberella_auto_gen_test_119() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "3F.Gv.QK.xP.Ya.bo.s8.wZ.bI.Cf.k7.Kt.i2.wF", "3F.Gv.QK.xP.Ya.bo.s8.wZ.bI.Cf.k7.Kt.i2.wF.Hj");
}

#[test]
fn hiberella_auto_gen_test_120() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 1;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Pg.5t.GB.fb.pP.Jb.sR.e0.fV.3T.2p.7W.7V.un.oJ", "Pg.5t.GB.fb.pP.Jb.sR.e0.fV.3T.2p.7W.7V.un.oJ");
}

#[test]
fn hiberella_auto_gen_test_121() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "XC", "XC");
}

#[test]
fn hiberella_auto_gen_test_122() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "qs", "qs.Jn");
}

#[test]
fn hiberella_auto_gen_test_123() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "pN.H3", "pN.H3");
}

#[test]
fn hiberella_auto_gen_test_124() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "PW", "PW.iY.L2");
}

#[test]
fn hiberella_auto_gen_test_125() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "WR.uZ", "WR.uZ.wJ");
}

#[test]
fn hiberella_auto_gen_test_126() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "wS.ht.w6", "wS.ht.w6");
}

#[test]
fn hiberella_auto_gen_test_127() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Hs", "Hs.q8.ad.Oc");
}

#[test]
fn hiberella_auto_gen_test_128() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "yG.V9", "yG.V9.za.eF");
}

#[test]
fn hiberella_auto_gen_test_129() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "DD.Q8.aI", "DD.Q8.aI.vY");
}

#[test]
fn hiberella_auto_gen_test_130() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "CS.fc.Tt.nw", "CS.fc.Tt.nw");
}

#[test]
fn hiberella_auto_gen_test_131() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "wz", "wz.lU.jZ.DF.Le");
}

#[test]
fn hiberella_auto_gen_test_132() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "qD.W4", "qD.W4.j1.vd.X2");
}

#[test]
fn hiberella_auto_gen_test_133() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Ya.xu.DJ", "Ya.xu.DJ.HC.KR");
}

#[test]
fn hiberella_auto_gen_test_134() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "fc.1u.za.8L", "fc.1u.za.8L.qR");
}

#[test]
fn hiberella_auto_gen_test_135() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "L6.5u.bA.x4.p3", "L6.5u.bA.x4.p3");
}

#[test]
fn hiberella_auto_gen_test_136() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "7f", "7f.Y0.c3.kZ.5c.0a");
}

#[test]
fn hiberella_auto_gen_test_137() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "8P.VR", "8P.VR.3z.9j.h9.u0");
}

#[test]
fn hiberella_auto_gen_test_138() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Cc.Vh.bF", "Cc.Vh.bF.8l.3t.6I");
}

#[test]
fn hiberella_auto_gen_test_139() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "hH.UV.rZ.oY", "hH.UV.rZ.oY.08.3L");
}

#[test]
fn hiberella_auto_gen_test_140() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "H6.ps.NY.CM.IQ", "H6.ps.NY.CM.IQ.hY");
}

#[test]
fn hiberella_auto_gen_test_141() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "y2.nC.wv.jB.d2.G3", "y2.nC.wv.jB.d2.G3");
}

#[test]
fn hiberella_auto_gen_test_142() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "7e", "7e.wy.OC.JM.4H.09.8j");
}

#[test]
fn hiberella_auto_gen_test_143() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Ce.WW", "Ce.WW.bc.EG.kb.Yd.Pa");
}

#[test]
fn hiberella_auto_gen_test_144() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "l9.6Q.rB", "l9.6Q.rB.BI.K3.5X.l4");
}

#[test]
fn hiberella_auto_gen_test_145() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "ZM.ty.bk.eV", "ZM.ty.bk.eV.bQ.8x.kf");
}

#[test]
fn hiberella_auto_gen_test_146() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "6p.O1.oJ.4l.dT", "6p.O1.oJ.4l.dT.qP.Mf");
}

#[test]
fn hiberella_auto_gen_test_147() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "9q.Jm.Zr.ep.oU.3d", "9q.Jm.Zr.ep.oU.3d.5n");
}

#[test]
fn hiberella_auto_gen_test_148() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "YR.Xz.rB.fB.6S.Jl.Os", "YR.Xz.rB.fB.6S.Jl.Os");
}

#[test]
fn hiberella_auto_gen_test_149() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "FH", "FH.wk.8x.z0.45.jL.AP.Af");
}

#[test]
fn hiberella_auto_gen_test_150() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Tc.wG", "Tc.wG.Jo.7i.sU.70.ku.y5");
}

#[test]
fn hiberella_auto_gen_test_151() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "rf.Jy.4n", "rf.Jy.4n.Z2.Gp.rg.L8.gt");
}

#[test]
fn hiberella_auto_gen_test_152() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "IR.Hd.zP.eG", "IR.Hd.zP.eG.Pd.ie.vL.zA");
}

#[test]
fn hiberella_auto_gen_test_153() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "NW.Jo.jZ.bD.xE", "NW.Jo.jZ.bD.xE.7A.9n.Oi");
}

#[test]
fn hiberella_auto_gen_test_154() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "nL.BN.Y5.Gt.CB.9J", "nL.BN.Y5.Gt.CB.9J.yq.cy");
}

#[test]
fn hiberella_auto_gen_test_155() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "zc.ZL.He.LP.Di.lk.YF", "zc.ZL.He.LP.Di.lk.YF.y0");
}

#[test]
fn hiberella_auto_gen_test_156() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "tz.B4.fd.Mj.cj.xE.XW.4l", "tz.B4.fd.Mj.cj.xE.XW.4l");
}

#[test]
fn hiberella_auto_gen_test_157() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "7Y", "7Y.A0.lR.lv.o8.Wl.UO.Pf.iT");
}

#[test]
fn hiberella_auto_gen_test_158() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "IT.RO", "IT.RO.wA.LI.tQ.JO.WW.8w.q2");
}

#[test]
fn hiberella_auto_gen_test_159() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "WC.XQ.ra", "WC.XQ.ra.Nv.Lc.lK.Gz.Wv.Wk");
}

#[test]
fn hiberella_auto_gen_test_160() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "n2.yr.2I.Zz", "n2.yr.2I.Zz.yW.Py.6w.9Q.PI");
}

#[test]
fn hiberella_auto_gen_test_161() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "TA.OD.VA.cd.uD", "TA.OD.VA.cd.uD.Es.FI.SM.XG");
}

#[test]
fn hiberella_auto_gen_test_162() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "ae.pW.z5.dp.Kb.12", "ae.pW.z5.dp.Kb.12.C4.FR.F1");
}

#[test]
fn hiberella_auto_gen_test_163() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "C9.3g.Yw.8z.QD.pL.x3", "C9.3g.Yw.8z.QD.pL.x3.Td.wh");
}

#[test]
fn hiberella_auto_gen_test_164() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "HD.H3.b9.DU.rQ.hq.sy.FH", "HD.H3.b9.DU.rQ.hq.sy.FH.LY");
}

#[test]
fn hiberella_auto_gen_test_165() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "kj.j6.uG.ag.vm.4n.u9.kQ.SB", "kj.j6.uG.ag.vm.4n.u9.kQ.SB");
}

#[test]
fn hiberella_auto_gen_test_166() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "81", "81.R9.hI.k4.zO.L9.QE.of.8b.H0");
}

#[test]
fn hiberella_auto_gen_test_167() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "WL.pg", "WL.pg.yU.ih.fA.dk.2r.40.WZ.l5");
}

#[test]
fn hiberella_auto_gen_test_168() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "MK.1W.df", "MK.1W.df.R3.lP.Cs.iV.mS.0z.z6");
}

#[test]
fn hiberella_auto_gen_test_169() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "wX.Ka.rJ.Fa", "wX.Ka.rJ.Fa.3t.OR.xE.qF.N2.wl");
}

#[test]
fn hiberella_auto_gen_test_170() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Kp.kN.ad.hL.Uv", "Kp.kN.ad.hL.Uv.EP.FQ.IB.tG.Yx");
}

#[test]
fn hiberella_auto_gen_test_171() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "cp.uC.sb.ya.0a.wU", "cp.uC.sb.ya.0a.wU.ED.6L.1y.Wg");
}

#[test]
fn hiberella_auto_gen_test_172() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "JA.CV.eF.VO.UE.Ce.5p", "JA.CV.eF.VO.UE.Ce.5p.Cz.cm.B4");
}

#[test]
fn hiberella_auto_gen_test_173() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "qM.DO.Do.j8.7I.xm.cV.yI", "qM.DO.Do.j8.7I.xm.cV.yI.10.wj");
}

#[test]
fn hiberella_auto_gen_test_174() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Qe.pB.nj.1o.6G.Ls.g0.VY.k9", "Qe.pB.nj.1o.6G.Ls.g0.VY.k9.Op");
}

#[test]
fn hiberella_auto_gen_test_175() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Kj.zc.OU.AT.4k.O6.99.eK.3r.Zm", "Kj.zc.OU.AT.4k.O6.99.eK.3r.Zm");
}

#[test]
fn hiberella_auto_gen_test_176() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "fp", "fp.XZ.m1.x8.Hg.Nv.uy.DK.Rh.Dd.zp");
}

#[test]
fn hiberella_auto_gen_test_177() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Vz.jM", "Vz.jM.m1.rG.Oj.Fw.vK.iy.yD.qi.W0");
}

#[test]
fn hiberella_auto_gen_test_178() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "ts.VU.yj", "ts.VU.yj.ce.gR.WT.5u.Vg.bk.aG.Mh");
}

#[test]
fn hiberella_auto_gen_test_179() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "iS.Vc.K5.Zo", "iS.Vc.K5.Zo.bG.PI.SZ.xn.NY.54.D6");
}

#[test]
fn hiberella_auto_gen_test_180() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "1Q.7s.ae.ys.NJ", "1Q.7s.ae.ys.NJ.H8.jS.AD.DN.lM.eM");
}

#[test]
fn hiberella_auto_gen_test_181() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "6P.uL.vr.pT.v7.21", "6P.uL.vr.pT.v7.21.Gz.0T.kE.Lv.f1");
}

#[test]
fn hiberella_auto_gen_test_182() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "C9.DD.Hk.QF.uj.pF.Y7", "C9.DD.Hk.QF.uj.pF.Y7.3W.Mq.Ly.1i");
}

#[test]
fn hiberella_auto_gen_test_183() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "jW.hW.Ti.kG.nR.Uy.kA.HZ", "jW.hW.Ti.kG.nR.Uy.kA.HZ.1a.Sa.76");
}

#[test]
fn hiberella_auto_gen_test_184() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "LN.1f.Iq.fl.zh.N4.eZ.FP.hw", "LN.1f.Iq.fl.zh.N4.eZ.FP.hw.UV.Zf");
}

#[test]
fn hiberella_auto_gen_test_185() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "w6.SB.mq.6b.G0.Un.yR.FF.vn.Yc", "w6.SB.mq.6b.G0.Un.yR.FF.vn.Yc.Iz");
}

#[test]
fn hiberella_auto_gen_test_186() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "ux.LJ.dN.3F.1X.yG.ov.fv.hc.4N.rq", "ux.LJ.dN.3F.1X.yG.ov.fv.hc.4N.rq");
}

#[test]
fn hiberella_auto_gen_test_187() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "QL", "QL.IT.ni.ZS.ud.6p.DP.NA.Gv.op.pe.jd");
}

#[test]
fn hiberella_auto_gen_test_188() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "0j.wn", "0j.wn.Ke.He.xI.pK.HP.YS.zd.sP.Gk.vh");
}

#[test]
fn hiberella_auto_gen_test_189() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "SR.GP.TN", "SR.GP.TN.B8.r6.nk.qN.ao.xH.a8.mC.KW");
}

#[test]
fn hiberella_auto_gen_test_190() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "4C.Tv.2K.QC", "4C.Tv.2K.QC.I2.1h.tq.ur.hs.Xu.Ev.kE");
}

#[test]
fn hiberella_auto_gen_test_191() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "oA.cN.f7.lU.43", "oA.cN.f7.lU.43.V2.YM.e6.PG.BW.JI.6v");
}

#[test]
fn hiberella_auto_gen_test_192() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "kW.ub.hd.aZ.Z9.Ui", "kW.ub.hd.aZ.Z9.Ui.pX.hq.yR.t3.DU.8d");
}

#[test]
fn hiberella_auto_gen_test_193() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "E3.Nc.yc.Em.Ee.jY.tC", "E3.Nc.yc.Em.Ee.jY.tC.v1.j0.Sg.gR.PK");
}

#[test]
fn hiberella_auto_gen_test_194() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "IX.wQ.uU.lj.3l.BM.Sq.NL", "IX.wQ.uU.lj.3l.BM.Sq.NL.Od.K6.I0.iC");
}

#[test]
fn hiberella_auto_gen_test_195() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Yv.sI.eS.bh.8A.LY.5B.aX.9S", "Yv.sI.eS.bh.8A.LY.5B.aX.9S.Kx.Cg.bT");
}

#[test]
fn hiberella_auto_gen_test_196() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "1l.tb.Ns.98.tr.dg.aj.CZ.na.Um", "1l.tb.Ns.98.tr.dg.aj.CZ.na.Um.ZM.2I");
}

#[test]
fn hiberella_auto_gen_test_197() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "sx.Pa.rJ.aw.0P.sm.qL.G7.VF.Ve.mB", "sx.Pa.rJ.aw.0P.sm.qL.G7.VF.Ve.mB.us");
}

#[test]
fn hiberella_auto_gen_test_198() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "qw.bO.bn.DM.9l.1F.zB.2t.BB.bl.oK.Pj", "qw.bO.bn.DM.9l.1F.zB.2t.BB.bl.oK.Pj");
}

#[test]
fn hiberella_auto_gen_test_199() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "d2", "d2.nU.yv.gz.xF.nd.k1.vX.w0.Cm.6r.5Z.m4");
}

#[test]
fn hiberella_auto_gen_test_200() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "vR.NZ", "vR.NZ.nI.4M.Zw.nW.64.z1.jn.5B.N9.6A.8R");
}

#[test]
fn hiberella_auto_gen_test_201() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Pn.RW.SD", "Pn.RW.SD.aR.Vr.0t.r7.AF.G9.E0.TG.gp.tb");
}

#[test]
fn hiberella_auto_gen_test_202() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "ZR.dI.U6.BB", "ZR.dI.U6.BB.2g.oR.f3.fL.EB.ZM.YA.P7.Pr");
}

#[test]
fn hiberella_auto_gen_test_203() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "O8.iu.vB.xK.z5", "O8.iu.vB.xK.z5.jR.Ga.qj.Xe.VT.wj.bt.lz");
}

#[test]
fn hiberella_auto_gen_test_204() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "fO.wJ.mA.5Q.io.8U", "fO.wJ.mA.5Q.io.8U.WL.O8.3X.ZM.7M.em.Wl");
}

#[test]
fn hiberella_auto_gen_test_205() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "oY.mf.k6.hn.Dk.JW.jP", "oY.mf.k6.hn.Dk.JW.jP.uJ.WD.AZ.kx.C4.Kt");
}

#[test]
fn hiberella_auto_gen_test_206() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "aE.lk.Xd.6R.ZA.L6.U4.00", "aE.lk.Xd.6R.ZA.L6.U4.00.sF.IQ.fm.gl.nT");
}

#[test]
fn hiberella_auto_gen_test_207() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "ml.md.wI.Hw.Ny.1l.7V.sb.tE", "ml.md.wI.Hw.Ny.1l.7V.sb.tE.VM.cT.HH.W8");
}

#[test]
fn hiberella_auto_gen_test_208() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "YZ.3R.DU.2c.9G.Jb.kk.Ge.5z.xT", "YZ.3R.DU.2c.9G.Jb.kk.Ge.5z.xT.ck.5Q.9K");
}

#[test]
fn hiberella_auto_gen_test_209() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "UG.1T.mh.se.zG.eA.Fu.wr.bf.kD.K7", "UG.1T.mh.se.zG.eA.Fu.wr.bf.kD.K7.I0.g7");
}

#[test]
fn hiberella_auto_gen_test_210() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "VS.8n.V8.fT.TW.5D.X9.rE.4R.u0.MY.sT", "VS.8n.V8.fT.TW.5D.X9.rE.4R.u0.MY.sT.lX");
}

#[test]
fn hiberella_auto_gen_test_211() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "mg.kn.Wm.cr.fv.We.25.Xr.yI.Vi.gR.jR.Vj", "mg.kn.Wm.cr.fv.We.25.Xr.yI.Vi.gR.jR.Vj");
}

#[test]
fn hiberella_auto_gen_test_212() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Ym", "Ym.lD.x2.15.OV.mz.IL.2I.lA.P4.aA.Hh.JR.TW");
}

#[test]
fn hiberella_auto_gen_test_213() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "3C.sL", "3C.sL.Ir.su.Bt.RS.ue.zn.Iu.vY.aO.iW.t8.Sv");
}

#[test]
fn hiberella_auto_gen_test_214() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "WH.F9.00", "WH.F9.00.GV.GC.BV.Gt.Lb.2y.1o.4z.CL.Wh.Q7");
}

#[test]
fn hiberella_auto_gen_test_215() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "uQ.Fm.Pl.MG", "uQ.Fm.Pl.MG.nb.OS.hg.Jf.29.xX.2t.UJ.5g.ip");
}

#[test]
fn hiberella_auto_gen_test_216() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "V5.Iu.Jv.3g.Ql", "V5.Iu.Jv.3g.Ql.j9.FI.3m.qk.yx.2w.LL.Ts.HK");
}

#[test]
fn hiberella_auto_gen_test_217() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "tP.tG.K4.VE.9W.fL", "tP.tG.K4.VE.9W.fL.P9.Q1.Xv.lO.vf.Gd.bF.tV");
}

#[test]
fn hiberella_auto_gen_test_218() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "xP.ji.iN.00.3j.kD.t1", "xP.ji.iN.00.3j.kD.t1.1H.0e.yC.ur.0y.YM.lT");
}

#[test]
fn hiberella_auto_gen_test_219() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "uK.fC.Ry.Ym.eu.4L.sJ.Nq", "uK.fC.Ry.Ym.eu.4L.sJ.Nq.sm.BM.1C.DM.8t.Zj");
}

#[test]
fn hiberella_auto_gen_test_220() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "aM.GW.fT.hl.aW.qV.38.13.hO", "aM.GW.fT.hl.aW.qV.38.13.hO.S8.0i.SE.R5.J8");
}

#[test]
fn hiberella_auto_gen_test_221() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Zh.wd.TS.ls.aA.mN.P5.uX.My.5P", "Zh.wd.TS.ls.aA.mN.P5.uX.My.5P.wd.1L.ij.fj");
}

#[test]
fn hiberella_auto_gen_test_222() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "hI.Gy.UJ.rF.E5.it.wH.LE.d3.GS.y5", "hI.Gy.UJ.rF.E5.it.wH.LE.d3.GS.y5.05.cW.sb");
}

#[test]
fn hiberella_auto_gen_test_223() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Il.bP.SB.F5.Yb.Rx.7B.uQ.QB.JL.9I.1W", "Il.bP.SB.F5.Yb.Rx.7B.uQ.QB.JL.9I.1W.7D.1r");
}

#[test]
fn hiberella_auto_gen_test_224() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "F6.ad.oy.ts.ez.zw.Yl.xL.Ph.Wy.rj.Tj.ZD", "F6.ad.oy.ts.ez.zw.Yl.xL.Ph.Wy.rj.Tj.ZD.x8");
}

#[test]
fn hiberella_auto_gen_test_225() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "id.KU.gY.I7.wD.ao.HQ.Yu.j1.44.vT.Hn.4r.5r", "id.KU.gY.I7.wD.ao.HQ.Yu.j1.44.vT.Hn.4r.5r");
}

#[test]
fn hiberella_auto_gen_test_226() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "xf", "xf.EG.dw.Wq.4Z.uq.Nw.34.w7.aC.rs.Ar.7p.4r.7j");
}

#[test]
fn hiberella_auto_gen_test_227() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Tm.9s", "Tm.9s.hv.HH.1Y.aW.cE.kp.y0.RC.7U.fc.It.Qp.lv");
}

#[test]
fn hiberella_auto_gen_test_228() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Yb.Ok.9r", "Yb.Ok.9r.gM.Lk.zG.QU.ol.Xh.Uz.58.Mj.4j.FA.qJ");
}

#[test]
fn hiberella_auto_gen_test_229() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "cI.vi.Og.P9", "cI.vi.Og.P9.Ds.U7.AA.1f.Gp.Js.dX.In.f9.3t.s9");
}

#[test]
fn hiberella_auto_gen_test_230() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "4H.Rv.7Q.0F.ui", "4H.Rv.7Q.0F.ui.hN.Wt.Zk.s7.K5.OI.nC.E8.M3.XV");
}

#[test]
fn hiberella_auto_gen_test_231() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "mr.kd.5T.3x.BX.Lc", "mr.kd.5T.3x.BX.Lc.cE.ft.nr.UH.aj.cN.MB.Gc.5x");
}

#[test]
fn hiberella_auto_gen_test_232() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "7t.1L.us.Yo.k3.hq.p4", "7t.1L.us.Yo.k3.hq.p4.Q0.4Y.KY.BO.jZ.qH.1b.cr");
}

#[test]
fn hiberella_auto_gen_test_233() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Jv.ty.WR.cx.jr.Z2.y3.8c", "Jv.ty.WR.cx.jr.Z2.y3.8c.cG.63.Aq.cS.WF.kG.aF");
}

#[test]
fn hiberella_auto_gen_test_234() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "y2.Ex.sT.kE.y4.oy.3y.TT.a9", "y2.Ex.sT.kE.y4.oy.3y.TT.a9.bb.9X.tU.vn.UB.Tn");
}

#[test]
fn hiberella_auto_gen_test_235() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Jd.9F.n0.tM.D3.9N.ZI.La.bH.gF", "Jd.9F.n0.tM.D3.9N.ZI.La.bH.gF.df.bo.fu.cX.HB");
}

#[test]
fn hiberella_auto_gen_test_236() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Ie.vV.9I.Dc.P0.0k.QL.zV.Ei.1F.dn", "Ie.vV.9I.Dc.P0.0k.QL.zV.Ei.1F.dn.eG.r1.HR.tn");
}

#[test]
fn hiberella_auto_gen_test_237() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "TF.YB.KM.xv.EK.Hn.Mt.89.V7.wu.BP.pj", "TF.YB.KM.xv.EK.Hn.Mt.89.V7.wu.BP.pj.yG.li.Qd");
}

#[test]
fn hiberella_auto_gen_test_238() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "2k.Rn.i1.dD.Yn.L3.bH.aq.Ni.ZC.Eo.5B.1I", "2k.Rn.i1.dD.Yn.L3.bH.aq.Ni.ZC.Eo.5B.1I.34.Sm");
}

#[test]
fn hiberella_auto_gen_test_239() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "AD.YS.vx.DT.dd.FY.Pd.mL.AX.om.I6.tA.os.4e", "AD.YS.vx.DT.dd.FY.Pd.mL.AX.om.I6.tA.os.4e.FG");
}

#[test]
fn hiberella_auto_gen_test_240() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 2;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Fe.Ol.Ag.fV.2j.12.ii.LF.ZV.1X.Ws.gI.2A.k0.wD", "Fe.Ol.Ag.fV.2j.12.ii.LF.ZV.1X.Ws.gI.2A.k0.wD");
}

#[test]
fn hiberella_auto_gen_test_241() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "AD", "AD");
}

#[test]
fn hiberella_auto_gen_test_242() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Bo", "Bo.zW");
}

#[test]
fn hiberella_auto_gen_test_243() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Rj.rT", "Rj.rT");
}

#[test]
fn hiberella_auto_gen_test_244() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "nX", "nX.Eo.U2");
}

#[test]
fn hiberella_auto_gen_test_245() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "ZD.yE", "ZD.yE.57");
}

#[test]
fn hiberella_auto_gen_test_246() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "3L.jh.H0", "3L.jh.H0");
}

#[test]
fn hiberella_auto_gen_test_247() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "ny", "ny.yW.8I.Kc");
}

#[test]
fn hiberella_auto_gen_test_248() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "hQ.j8", "hQ.j8.Xc.73");
}

#[test]
fn hiberella_auto_gen_test_249() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "2u.9G.FC", "2u.9G.FC.Dq");
}

#[test]
fn hiberella_auto_gen_test_250() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Ay.ed.VZ.38", "Ay.ed.VZ.38");
}

#[test]
fn hiberella_auto_gen_test_251() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "ix", "ix.4J.oT.CO.Pw");
}

#[test]
fn hiberella_auto_gen_test_252() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Ms.9T", "Ms.9T.zN.s5.qa");
}

#[test]
fn hiberella_auto_gen_test_253() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "qN.ij.q3", "qN.ij.q3.LU.Ku");
}

#[test]
fn hiberella_auto_gen_test_254() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Tj.VE.Z3.Vf", "Tj.VE.Z3.Vf.ot");
}

#[test]
fn hiberella_auto_gen_test_255() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "u6.Sh.OL.pz.bf", "u6.Sh.OL.pz.bf");
}

#[test]
fn hiberella_auto_gen_test_256() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "NG", "NG.lZ.uW.yF.8O.La");
}

#[test]
fn hiberella_auto_gen_test_257() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "EC.52", "EC.52.33.ID.2b.Ts");
}

#[test]
fn hiberella_auto_gen_test_258() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "GC.1j.pN", "GC.1j.pN.oO.f1.kK");
}

#[test]
fn hiberella_auto_gen_test_259() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "WJ.Yq.gm.E2", "WJ.Yq.gm.E2.Lx.Kj");
}

#[test]
fn hiberella_auto_gen_test_260() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "UJ.Qz.9L.tj.FK", "UJ.Qz.9L.tj.FK.Kq");
}

#[test]
fn hiberella_auto_gen_test_261() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "fD.VA.c4.4k.A9.3w", "fD.VA.c4.4k.A9.3w");
}

#[test]
fn hiberella_auto_gen_test_262() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Dq", "Dq.IF.RK.5R.ZN.5H.Jc");
}

#[test]
fn hiberella_auto_gen_test_263() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "en.KH", "en.KH.8n.kW.3t.TF.It");
}

#[test]
fn hiberella_auto_gen_test_264() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "08.C8.5o", "08.C8.5o.DA.ef.E6.yT");
}

#[test]
fn hiberella_auto_gen_test_265() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "h1.zJ.vr.7b", "h1.zJ.vr.7b.QS.ME.7y");
}

#[test]
fn hiberella_auto_gen_test_266() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "MJ.Sw.RM.VY.oH", "MJ.Sw.RM.VY.oH.mf.d9");
}

#[test]
fn hiberella_auto_gen_test_267() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "y0.No.iq.yP.ET.H1", "y0.No.iq.yP.ET.H1.tf");
}

#[test]
fn hiberella_auto_gen_test_268() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "nx.BZ.KN.kq.Lr.g9.on", "nx.BZ.KN.kq.Lr.g9.on");
}

#[test]
fn hiberella_auto_gen_test_269() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "nL", "nL.JD.VY.9x.0d.tv.SN.6Y");
}

#[test]
fn hiberella_auto_gen_test_270() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "WA.eA", "WA.eA.RB.kB.dS.Xn.2l.iu");
}

#[test]
fn hiberella_auto_gen_test_271() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "ZH.9N.pE", "ZH.9N.pE.oM.AK.6f.uZ.no");
}

#[test]
fn hiberella_auto_gen_test_272() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "vY.rm.6K.nf", "vY.rm.6K.nf.6Z.u9.AE.OM");
}

#[test]
fn hiberella_auto_gen_test_273() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Dn.cE.7W.su.r2", "Dn.cE.7W.su.r2.cY.ei.4W");
}

#[test]
fn hiberella_auto_gen_test_274() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "mj.oo.UU.oC.QA.GB", "mj.oo.UU.oC.QA.GB.J1.iE");
}

#[test]
fn hiberella_auto_gen_test_275() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "JK.zz.Zz.he.lB.Nx.a2", "JK.zz.Zz.he.lB.Nx.a2.RI");
}

#[test]
fn hiberella_auto_gen_test_276() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "gl.n2.vb.Xh.r6.Xb.ca.GR", "gl.n2.vb.Xh.r6.Xb.ca.GR");
}

#[test]
fn hiberella_auto_gen_test_277() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "th", "th.pe.JE.ip.Um.nI.gc.6j.2U");
}

#[test]
fn hiberella_auto_gen_test_278() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "O6.Dr", "O6.Dr.CJ.yN.vl.2X.T9.c8.z7");
}

#[test]
fn hiberella_auto_gen_test_279() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "AT.I0.pR", "AT.I0.pR.0D.K7.91.tP.fP.d9");
}

#[test]
fn hiberella_auto_gen_test_280() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "g2.U7.AS.AY", "g2.U7.AS.AY.Lp.mg.Iu.Hw.A0");
}

#[test]
fn hiberella_auto_gen_test_281() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "7k.ZN.Yy.f1.ML", "7k.ZN.Yy.f1.ML.7m.Bh.SI.9g");
}

#[test]
fn hiberella_auto_gen_test_282() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "ku.oC.lm.wY.Vk.Db", "ku.oC.lm.wY.Vk.Db.FR.Lh.7K");
}

#[test]
fn hiberella_auto_gen_test_283() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "dJ.dc.Z8.21.27.7l.z5", "dJ.dc.Z8.21.27.7l.z5.Cc.mY");
}

#[test]
fn hiberella_auto_gen_test_284() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "n5.cl.RD.RU.GQ.ex.rl.DZ", "n5.cl.RD.RU.GQ.ex.rl.DZ.7D");
}

#[test]
fn hiberella_auto_gen_test_285() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "48.vN.uu.QU.Dd.JF.4D.q1.Fl", "48.vN.uu.QU.Dd.JF.4D.q1.Fl");
}

#[test]
fn hiberella_auto_gen_test_286() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "2H", "2H.gm.ds.p9.CO.ws.o0.Pt.VU.iH");
}

#[test]
fn hiberella_auto_gen_test_287() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "kG.BC", "kG.BC.fu.y1.UC.hc.1N.OA.BL.g2");
}

#[test]
fn hiberella_auto_gen_test_288() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "vi.7z.PW", "vi.7z.PW.sf.Be.Wx.Z4.AG.3i.Kc");
}

#[test]
fn hiberella_auto_gen_test_289() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "mt.0w.or.YG", "mt.0w.or.YG.x2.FA.sd.N8.5T.ZC");
}

#[test]
fn hiberella_auto_gen_test_290() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "5d.Va.xj.5L.VG", "5d.Va.xj.5L.VG.EL.g8.ss.Oh.F2");
}

#[test]
fn hiberella_auto_gen_test_291() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "lC.4w.aA.p6.ki.xY", "lC.4w.aA.p6.ki.xY.xB.Na.ZQ.uB");
}

#[test]
fn hiberella_auto_gen_test_292() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "HA.eH.oW.cI.BC.bE.MQ", "HA.eH.oW.cI.BC.bE.MQ.2C.i0.59");
}

#[test]
fn hiberella_auto_gen_test_293() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "5r.y2.rF.TQ.TW.fH.Vm.aE", "5r.y2.rF.TQ.TW.fH.Vm.aE.KU.j0");
}

#[test]
fn hiberella_auto_gen_test_294() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "nn.Ze.Ip.Oe.jK.TC.b5.2s.bZ", "nn.Ze.Ip.Oe.jK.TC.b5.2s.bZ.Le");
}

#[test]
fn hiberella_auto_gen_test_295() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Z9.al.Ca.4t.fM.0o.mv.3E.cr.XA", "Z9.al.Ca.4t.fM.0o.mv.3E.cr.XA");
}

#[test]
fn hiberella_auto_gen_test_296() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "AO", "AO.lL.7j.rV.Lr.UH.03.zj.F1.lA.5n");
}

#[test]
fn hiberella_auto_gen_test_297() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "yK.D5", "yK.D5.DK.N1.HZ.FG.Uz.8T.jh.4S.MQ");
}

#[test]
fn hiberella_auto_gen_test_298() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "NO.BV.fl", "NO.BV.fl.OP.Ai.i2.VI.JA.2J.yt.SJ");
}

#[test]
fn hiberella_auto_gen_test_299() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "98.6M.qg.BN", "98.6M.qg.BN.aB.Zb.P8.wS.Uw.xU.Pu");
}

#[test]
fn hiberella_auto_gen_test_300() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "wQ.Vm.bJ.4N.tD", "wQ.Vm.bJ.4N.tD.uJ.jS.1h.in.wP.QL");
}

#[test]
fn hiberella_auto_gen_test_301() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "DN.Eu.s1.Pg.ug.Il", "DN.Eu.s1.Pg.ug.Il.wb.Dy.5m.8H.S4");
}

#[test]
fn hiberella_auto_gen_test_302() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Hh.Yd.Eq.0G.PT.od.U1", "Hh.Yd.Eq.0G.PT.od.U1.Uo.X8.ig.fo");
}

#[test]
fn hiberella_auto_gen_test_303() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Xl.p6.xM.TN.UU.4M.TB.bs", "Xl.p6.xM.TN.UU.4M.TB.bs.1o.yf.zv");
}

#[test]
fn hiberella_auto_gen_test_304() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "G7.FY.GJ.4V.mm.VC.9p.Vp.BP", "G7.FY.GJ.4V.mm.VC.9p.Vp.BP.Da.1B");
}

#[test]
fn hiberella_auto_gen_test_305() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "3g.Gg.n5.bl.hg.V9.FW.Mq.gV.oM", "3g.Gg.n5.bl.hg.V9.FW.Mq.gV.oM.wl");
}

#[test]
fn hiberella_auto_gen_test_306() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "R5.0D.AQ.fP.OX.E2.QG.EW.p2.3z.Qj", "R5.0D.AQ.fP.OX.E2.QG.EW.p2.3z.Qj");
}

#[test]
fn hiberella_auto_gen_test_307() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Va", "Va.aa.Fn.SK.an.dv.mo.yq.lO.2P.J3.Jp");
}

#[test]
fn hiberella_auto_gen_test_308() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "UW.4w", "UW.4w.zZ.tl.Sx.Df.Tw.ce.gx.81.Gm.lL");
}

#[test]
fn hiberella_auto_gen_test_309() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "eR.wH.Z0", "eR.wH.Z0.u6.k5.yR.BX.VQ.vb.xw.XB.mv");
}

#[test]
fn hiberella_auto_gen_test_310() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "fJ.Jg.8G.XS", "fJ.Jg.8G.XS.Dl.Gi.AO.LC.7I.Qq.UM.h9");
}

#[test]
fn hiberella_auto_gen_test_311() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "LE.sQ.Eg.AM.Ge", "LE.sQ.Eg.AM.Ge.5J.dC.Yp.is.ZM.Er.S7");
}

#[test]
fn hiberella_auto_gen_test_312() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Wh.uq.zX.Q6.hT.ic", "Wh.uq.zX.Q6.hT.ic.FB.Gm.vC.XM.YR.Ot");
}

#[test]
fn hiberella_auto_gen_test_313() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "y9.VQ.fK.Pl.Gt.qP.WZ", "y9.VQ.fK.Pl.Gt.qP.WZ.FD.wb.hq.At.8U");
}

#[test]
fn hiberella_auto_gen_test_314() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Bb.nN.SP.Vi.2g.7K.6e.q6", "Bb.nN.SP.Vi.2g.7K.6e.q6.CU.sU.Ax.RH");
}

#[test]
fn hiberella_auto_gen_test_315() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "54.wC.kr.GP.K3.uy.KT.9F.yH", "54.wC.kr.GP.K3.uy.KT.9F.yH.Wp.c8.R6");
}

#[test]
fn hiberella_auto_gen_test_316() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Ls.OD.Px.Cu.7t.If.a0.Kg.7i.8j", "Ls.OD.Px.Cu.7t.If.a0.Kg.7i.8j.nB.lj");
}

#[test]
fn hiberella_auto_gen_test_317() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "24.wR.zO.Tn.ww.UR.K7.h7.V0.9F.mP", "24.wR.zO.Tn.ww.UR.K7.h7.V0.9F.mP.J9");
}

#[test]
fn hiberella_auto_gen_test_318() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Vi.Nq.nk.jN.PG.62.A5.ay.WB.nP.IL.Ps", "Vi.Nq.nk.jN.PG.62.A5.ay.WB.nP.IL.Ps");
}

#[test]
fn hiberella_auto_gen_test_319() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "t4", "t4.qS.cE.l7.Qd.t2.d0.Jf.A9.JH.s2.8b.ZU");
}

#[test]
fn hiberella_auto_gen_test_320() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Nm.D8", "Nm.D8.9z.uT.uT.U8.8r.5f.ia.O0.98.LS.Cs");
}

#[test]
fn hiberella_auto_gen_test_321() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Z6.5G.kY", "Z6.5G.kY.wI.Gj.Vm.1k.3V.DW.mu.V0.sz.Cw");
}

#[test]
fn hiberella_auto_gen_test_322() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Gr.bx.Aw.ju", "Gr.bx.Aw.ju.6X.Wm.L3.81.pn.ZM.5W.wZ.89");
}

#[test]
fn hiberella_auto_gen_test_323() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "xr.VJ.Al.Ow.zK", "xr.VJ.Al.Ow.zK.td.0z.WU.O9.Ry.e1.Nz.RB");
}

#[test]
fn hiberella_auto_gen_test_324() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "oI.dW.Tq.SD.BX.Xl", "oI.dW.Tq.SD.BX.Xl.7N.0t.t7.pL.wO.Tu.d1");
}

#[test]
fn hiberella_auto_gen_test_325() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "qL.Sk.9b.Jh.u1.Kn.Xk", "qL.Sk.9b.Jh.u1.Kn.Xk.cS.6N.iN.f4.OM.SQ");
}

#[test]
fn hiberella_auto_gen_test_326() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Jy.3f.wu.15.Ue.bO.Gh.DY", "Jy.3f.wu.15.Ue.bO.Gh.DY.7o.AP.ak.5B.Pf");
}

#[test]
fn hiberella_auto_gen_test_327() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "6N.4D.uY.lA.WZ.Lh.Zp.zU.pN", "6N.4D.uY.lA.WZ.Lh.Zp.zU.pN.2E.gV.BW.eA");
}

#[test]
fn hiberella_auto_gen_test_328() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "3U.2O.92.FR.R4.Ah.pv.cS.4v.cR", "3U.2O.92.FR.R4.Ah.pv.cS.4v.cR.3f.Ir.mQ");
}

#[test]
fn hiberella_auto_gen_test_329() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "dD.n6.Yi.Y1.1q.ph.u7.w8.5W.D3.jE", "dD.n6.Yi.Y1.1q.ph.u7.w8.5W.D3.jE.y2.JM");
}

#[test]
fn hiberella_auto_gen_test_330() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "G9.cx.dD.zb.xV.E4.5R.QT.ei.z7.uX.Ry", "G9.cx.dD.zb.xV.E4.5R.QT.ei.z7.uX.Ry.bl");
}

#[test]
fn hiberella_auto_gen_test_331() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "yU.KK.3s.Y1.FI.AP.J5.HR.5Q.d6.eZ.Hv.ie", "yU.KK.3s.Y1.FI.AP.J5.HR.5Q.d6.eZ.Hv.ie");
}

#[test]
fn hiberella_auto_gen_test_332() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "1K", "1K.Ev.Ae.yt.9o.67.8d.EJ.2c.Bg.rn.0m.5j.fZ");
}

#[test]
fn hiberella_auto_gen_test_333() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "f0.wS", "f0.wS.Iz.z3.Ol.E6.zW.Lc.KQ.rr.Vm.LI.vk.P4");
}

#[test]
fn hiberella_auto_gen_test_334() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "ML.RW.u8", "ML.RW.u8.LF.Gs.GY.Fh.Lx.zs.0X.ef.Rt.69.xA");
}

#[test]
fn hiberella_auto_gen_test_335() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Ct.dd.ep.uL", "Ct.dd.ep.uL.Ee.Zw.oL.de.ob.Zr.OP.xl.YN.jq");
}

#[test]
fn hiberella_auto_gen_test_336() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Zp.IU.46.4q.S9", "Zp.IU.46.4q.S9.Hs.WK.GL.pv.W7.cs.3J.xb.ab");
}

#[test]
fn hiberella_auto_gen_test_337() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "th.XP.Rs.DG.2F.40", "th.XP.Rs.DG.2F.40.P0.um.jW.xl.Eq.aw.z0.Bh");
}

#[test]
fn hiberella_auto_gen_test_338() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "3P.WB.Rv.ww.yx.SR.M0", "3P.WB.Rv.ww.yx.SR.M0.A3.Sy.FD.rr.uk.AZ.IE");
}

#[test]
fn hiberella_auto_gen_test_339() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "x6.5u.OI.KB.uC.pK.Ai.0R", "x6.5u.OI.KB.uC.pK.Ai.0R.Uq.pt.3F.5s.6g.Cl");
}

#[test]
fn hiberella_auto_gen_test_340() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Y5.z9.FO.5n.Qd.HW.aU.zh.Z9", "Y5.z9.FO.5n.Qd.HW.aU.zh.Z9.kP.hq.7M.Ov.Ez");
}

#[test]
fn hiberella_auto_gen_test_341() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "BN.Vs.Ma.4b.EI.Ww.iB.ne.Vp.uW", "BN.Vs.Ma.4b.EI.Ww.iB.ne.Vp.uW.el.8r.kx.GX");
}

#[test]
fn hiberella_auto_gen_test_342() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "gE.8V.iU.nz.dJ.fY.Lk.E5.xt.gK.NZ", "gE.8V.iU.nz.dJ.fY.Lk.E5.xt.gK.NZ.la.RM.5N");
}

#[test]
fn hiberella_auto_gen_test_343() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Qi.RJ.WS.zi.op.3t.qi.U1.ZQ.0w.Im.nf", "Qi.RJ.WS.zi.op.3t.qi.U1.ZQ.0w.Im.nf.vb.oS");
}

#[test]
fn hiberella_auto_gen_test_344() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "IK.bL.of.iF.uT.47.H5.lH.6e.8c.aO.0W.4y", "IK.bL.of.iF.uT.47.H5.lH.6e.8c.aO.0W.4y.Av");
}

#[test]
fn hiberella_auto_gen_test_345() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Eg.Tb.gH.AY.4P.if.6i.Ih.ge.y2.fD.lU.sE.XC", "Eg.Tb.gH.AY.4P.if.6i.Ih.ge.y2.fD.lU.sE.XC");
}

#[test]
fn hiberella_auto_gen_test_346() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "9J", "9J.bO.9h.Rq.Yw.Yt.TQ.Rq.zX.xd.lW.Kl.A0.Yx.Ph");
}

#[test]
fn hiberella_auto_gen_test_347() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "77.s1", "77.s1.4Q.vw.Y8.ko.v9.uh.6x.QM.Up.YS.2k.A8.5C");
}

#[test]
fn hiberella_auto_gen_test_348() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Q8.r3.Ar", "Q8.r3.Ar.C6.x8.55.cZ.50.Sf.b7.VC.nS.GV.tp.GN");
}

#[test]
fn hiberella_auto_gen_test_349() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "1C.Tw.WJ.SD", "1C.Tw.WJ.SD.Cs.Zv.VV.Z4.65.ha.RP.u8.bK.Us.Um");
}

#[test]
fn hiberella_auto_gen_test_350() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "xF.Xo.Hj.QY.VP", "xF.Xo.Hj.QY.VP.hC.y1.Qd.A1.bC.1Z.RC.oz.rk.tv");
}

#[test]
fn hiberella_auto_gen_test_351() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "wd.kb.lX.6h.C6.LQ", "wd.kb.lX.6h.C6.LQ.59.Gs.zq.Zc.s1.14.Lq.mJ.WE");
}

#[test]
fn hiberella_auto_gen_test_352() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "ky.RB.vj.BX.th.5J.pv", "ky.RB.vj.BX.th.5J.pv.mM.BM.QJ.lU.tI.13.KG.xU");
}

#[test]
fn hiberella_auto_gen_test_353() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "dz.Ks.ts.9R.u4.ln.eP.bW", "dz.Ks.ts.9R.u4.ln.eP.bW.A7.Lx.Bz.Iv.wN.qh.Ab");
}

#[test]
fn hiberella_auto_gen_test_354() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "nC.Qp.YC.u4.Uh.Kl.ky.xX.yo", "nC.Qp.YC.u4.Uh.Kl.ky.xX.yo.aQ.hF.Il.st.K5.io");
}

#[test]
fn hiberella_auto_gen_test_355() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "e6.Bl.NZ.Jv.dN.vw.K5.t4.mt.P7", "e6.Bl.NZ.Jv.dN.vw.K5.t4.mt.P7.4R.zf.GE.fg.4y");
}

#[test]
fn hiberella_auto_gen_test_356() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "aR.a7.I8.TS.n8.RJ.DB.er.yB.th.Oz", "aR.a7.I8.TS.n8.RJ.DB.er.yB.th.Oz.hc.UD.2W.2z");
}

#[test]
fn hiberella_auto_gen_test_357() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "v1.uL.mP.Dq.YW.i5.yK.zh.VP.ni.h1.2e", "v1.uL.mP.Dq.YW.i5.yK.zh.VP.ni.h1.2e.ar.g2.SK");
}

#[test]
fn hiberella_auto_gen_test_358() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Mk.9t.FF.po.l7.Sy.1x.A6.ra.y4.l9.XL.2l", "Mk.9t.FF.po.l7.Sy.1x.A6.ra.y4.l9.XL.2l.7z.oH");
}

#[test]
fn hiberella_auto_gen_test_359() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "tO.2d.s8.Qw.Z4.VQ.1N.ah.SL.96.hs.tE.lg.j4", "tO.2d.s8.Qw.Z4.VQ.1N.ah.SL.96.hs.tE.lg.j4.rk");
}

#[test]
fn hiberella_auto_gen_test_360() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 3;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "sA.tr.Lw.VO.V4.kP.Qk.be.Ho.Zq.Hj.pp.GB.j6.CU", "sA.tr.Lw.VO.V4.kP.Qk.be.Ho.Zq.Hj.pp.GB.j6.CU");
}

#[test]
fn hiberella_auto_gen_test_361() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "N5", "N5");
}

#[test]
fn hiberella_auto_gen_test_362() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "AX", "AX.EN");
}

#[test]
fn hiberella_auto_gen_test_363() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "EY.PP", "EY.PP");
}

#[test]
fn hiberella_auto_gen_test_364() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "La", "La.6T.YA");
}

#[test]
fn hiberella_auto_gen_test_365() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "20.3m", "20.3m.18");
}

#[test]
fn hiberella_auto_gen_test_366() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "W0.bI.Tx", "W0.bI.Tx");
}

#[test]
fn hiberella_auto_gen_test_367() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "re", "re.V3.je.CT");
}

#[test]
fn hiberella_auto_gen_test_368() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "D3.Dx", "D3.Dx.rr.Ll");
}

#[test]
fn hiberella_auto_gen_test_369() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Il.zZ.3X", "Il.zZ.3X.gE");
}

#[test]
fn hiberella_auto_gen_test_370() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "px.qp.aA.lF", "px.qp.aA.lF");
}

#[test]
fn hiberella_auto_gen_test_371() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Wv", "Wv.Bc.mO.8I.Fz");
}

#[test]
fn hiberella_auto_gen_test_372() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "1A.2a", "1A.2a.Lp.JZ.VH");
}

#[test]
fn hiberella_auto_gen_test_373() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "zr.vX.8C", "zr.vX.8C.5N.vo");
}

#[test]
fn hiberella_auto_gen_test_374() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "cs.MD.IC.LD", "cs.MD.IC.LD.SX");
}

#[test]
fn hiberella_auto_gen_test_375() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "PS.A1.jc.Pw.ZR", "PS.A1.jc.Pw.ZR");
}

#[test]
fn hiberella_auto_gen_test_376() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "9t", "9t.zp.Lz.mr.jf.rM");
}

#[test]
fn hiberella_auto_gen_test_377() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "cT.W9", "cT.W9.yR.Ed.V8.C3");
}

#[test]
fn hiberella_auto_gen_test_378() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "6A.xK.1j", "6A.xK.1j.M0.21.Pm");
}

#[test]
fn hiberella_auto_gen_test_379() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "jT.2t.zc.Zn", "jT.2t.zc.Zn.Ja.7B");
}

#[test]
fn hiberella_auto_gen_test_380() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "h0.5l.A0.yR.Gs", "h0.5l.A0.yR.Gs.Gi");
}

#[test]
fn hiberella_auto_gen_test_381() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "k8.NC.Eq.6M.sT.F2", "k8.NC.Eq.6M.sT.F2");
}

#[test]
fn hiberella_auto_gen_test_382() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "ap", "ap.6E.Dj.fo.Ac.7p.If");
}

#[test]
fn hiberella_auto_gen_test_383() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "a8.4Q", "a8.4Q.Ys.oc.Um.rS.jA");
}

#[test]
fn hiberella_auto_gen_test_384() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "jL.N9.rp", "jL.N9.rp.kz.Dr.mQ.ti");
}

#[test]
fn hiberella_auto_gen_test_385() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "QV.ul.cD.Of", "QV.ul.cD.Of.RP.WD.Gk");
}

#[test]
fn hiberella_auto_gen_test_386() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Se.cp.mc.IC.ec", "Se.cp.mc.IC.ec.8T.3i");
}

#[test]
fn hiberella_auto_gen_test_387() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "d4.TZ.od.LZ.GE.gk", "d4.TZ.od.LZ.GE.gk.Za");
}

#[test]
fn hiberella_auto_gen_test_388() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "tD.pW.u8.Qp.6W.8n.dG", "tD.pW.u8.Qp.6W.8n.dG");
}

#[test]
fn hiberella_auto_gen_test_389() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "pq", "pq.V5.hS.BU.es.an.Ho.VJ");
}

#[test]
fn hiberella_auto_gen_test_390() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "o4.GS", "o4.GS.Zm.UR.A6.SG.pU.4d");
}

#[test]
fn hiberella_auto_gen_test_391() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Sd.dl.lu", "Sd.dl.lu.bO.Vz.uO.9p.Wc");
}

#[test]
fn hiberella_auto_gen_test_392() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "JU.90.cO.UV", "JU.90.cO.UV.Vz.wR.8y.MN");
}

#[test]
fn hiberella_auto_gen_test_393() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "9Z.4o.Pr.m7.dy", "9Z.4o.Pr.m7.dy.Ks.P9.gl");
}

#[test]
fn hiberella_auto_gen_test_394() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "0h.DQ.YO.tU.li.al", "0h.DQ.YO.tU.li.al.OW.CQ");
}

#[test]
fn hiberella_auto_gen_test_395() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "A6.mb.3V.Af.PF.wV.mz", "A6.mb.3V.Af.PF.wV.mz.PN");
}

#[test]
fn hiberella_auto_gen_test_396() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "5f.WU.vm.wJ.pv.HE.vE.4v", "5f.WU.vm.wJ.pv.HE.vE.4v");
}

#[test]
fn hiberella_auto_gen_test_397() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "6a", "6a.op.0J.kx.DK.JY.N5.Qq.AK");
}

#[test]
fn hiberella_auto_gen_test_398() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "YI.dB", "YI.dB.3W.wu.6c.NR.yh.NE.vP");
}

#[test]
fn hiberella_auto_gen_test_399() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "yD.YV.L4", "yD.YV.L4.Tc.vm.Qv.MJ.gv.GK");
}

#[test]
fn hiberella_auto_gen_test_400() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "WU.mz.9W.Xr", "WU.mz.9W.Xr.z7.tY.FF.8c.r0");
}

#[test]
fn hiberella_auto_gen_test_401() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "fL.kd.o5.Ot.zw", "fL.kd.o5.Ot.zw.yM.7v.QN.N4");
}

#[test]
fn hiberella_auto_gen_test_402() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "sb.zq.aE.Yc.Bh.vz", "sb.zq.aE.Yc.Bh.vz.b5.pS.BS");
}

#[test]
fn hiberella_auto_gen_test_403() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Me.gO.TE.X0.hF.dC.pH", "Me.gO.TE.X0.hF.dC.pH.6S.4D");
}

#[test]
fn hiberella_auto_gen_test_404() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "xp.gx.jQ.3d.pz.9o.OS.ZH", "xp.gx.jQ.3d.pz.9o.OS.ZH.36");
}

#[test]
fn hiberella_auto_gen_test_405() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "cY.iw.J8.8a.xf.wj.mN.x1.Wk", "cY.iw.J8.8a.xf.wj.mN.x1.Wk");
}

#[test]
fn hiberella_auto_gen_test_406() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "XL", "XL.J8.ok.B5.Iz.rc.tU.cN.O6.7K");
}

#[test]
fn hiberella_auto_gen_test_407() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "8N.M7", "8N.M7.Pv.HS.xF.ru.mW.Ce.9k.Wk");
}

#[test]
fn hiberella_auto_gen_test_408() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "8r.kz.l3", "8r.kz.l3.tP.c7.kA.pH.VU.2v.YY");
}

#[test]
fn hiberella_auto_gen_test_409() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "UF.tG.fH.RC", "UF.tG.fH.RC.dX.Jp.ii.hO.Qq.oh");
}

#[test]
fn hiberella_auto_gen_test_410() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "uf.kg.cA.pE.KP", "uf.kg.cA.pE.KP.Cd.ef.Rh.LQ.NI");
}

#[test]
fn hiberella_auto_gen_test_411() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "JD.UO.iE.1Q.Ns.Ki", "JD.UO.iE.1Q.Ns.Ki.Mc.WH.rw.aq");
}

#[test]
fn hiberella_auto_gen_test_412() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "FY.vL.VD.Ns.5S.Hg.iy", "FY.vL.VD.Ns.5S.Hg.iy.da.5K.Nh");
}

#[test]
fn hiberella_auto_gen_test_413() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "tN.yB.U2.av.lk.cl.Gb.Ks", "tN.yB.U2.av.lk.cl.Gb.Ks.tQ.I6");
}

#[test]
fn hiberella_auto_gen_test_414() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "3z.hL.vT.NI.35.r0.7h.L9.Gx", "3z.hL.vT.NI.35.r0.7h.L9.Gx.Db");
}

#[test]
fn hiberella_auto_gen_test_415() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Wx.JY.Ui.4B.uB.SR.4d.Jd.RH.6q", "Wx.JY.Ui.4B.uB.SR.4d.Jd.RH.6q");
}

#[test]
fn hiberella_auto_gen_test_416() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "lu", "lu.bm.Aq.5U.tz.lY.DW.os.tT.PA.07");
}

#[test]
fn hiberella_auto_gen_test_417() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "BQ.tZ", "BQ.tZ.4C.Gw.Fx.hg.SF.op.OL.Ml.xY");
}

#[test]
fn hiberella_auto_gen_test_418() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "TO.XP.eu", "TO.XP.eu.jD.61.b5.i1.vQ.fv.xi.G9");
}

#[test]
fn hiberella_auto_gen_test_419() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "jf.ax.Cg.6F", "jf.ax.Cg.6F.Oj.7V.Xw.2p.mG.nf.By");
}

#[test]
fn hiberella_auto_gen_test_420() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "pu.kt.mz.qH.zh", "pu.kt.mz.qH.zh.Dc.6o.Xl.0g.0D.1c");
}

#[test]
fn hiberella_auto_gen_test_421() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "wM.om.CZ.aE.pA.SK", "wM.om.CZ.aE.pA.SK.Th.yo.XM.mP.s4");
}

#[test]
fn hiberella_auto_gen_test_422() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "68.Fx.Eo.2N.nt.XD.Yw", "68.Fx.Eo.2N.nt.XD.Yw.mb.IF.bP.zo");
}

#[test]
fn hiberella_auto_gen_test_423() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "NA.xM.qN.CY.9g.3N.CD.12", "NA.xM.qN.CY.9g.3N.CD.12.90.R0.Im");
}

#[test]
fn hiberella_auto_gen_test_424() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "YA.bx.CN.bo.TH.xy.zU.nM.Va", "YA.bx.CN.bo.TH.xy.zU.nM.Va.0M.fQ");
}

#[test]
fn hiberella_auto_gen_test_425() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Kn.1i.hf.M9.8y.ue.AC.w5.9x.fu", "Kn.1i.hf.M9.8y.ue.AC.w5.9x.fu.5l");
}

#[test]
fn hiberella_auto_gen_test_426() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "xv.zv.yx.IW.z0.pU.pR.Ak.Wq.kI.YP", "xv.zv.yx.IW.z0.pU.pR.Ak.Wq.kI.YP");
}

#[test]
fn hiberella_auto_gen_test_427() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "nC", "nC.wl.E6.iB.eC.dG.at.Ch.cf.1L.Zw.ag");
}

#[test]
fn hiberella_auto_gen_test_428() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "7p.2o", "7p.2o.iS.7F.Kh.1C.ye.dh.p0.GR.Lf.qL");
}

#[test]
fn hiberella_auto_gen_test_429() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "AX.nF.67", "AX.nF.67.Rv.kc.rd.Em.oc.xB.GO.d2.fL");
}

#[test]
fn hiberella_auto_gen_test_430() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "7X.So.sC.26", "7X.So.sC.26.KH.b8.RN.OI.qz.TJ.Zx.Oe");
}

#[test]
fn hiberella_auto_gen_test_431() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Ov.43.di.IS.YD", "Ov.43.di.IS.YD.0l.w7.IJ.YD.Xc.LE.nM");
}

#[test]
fn hiberella_auto_gen_test_432() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Pn.2F.44.VM.DF.3V", "Pn.2F.44.VM.DF.3V.nA.h2.Rr.Lf.7B.tu");
}

#[test]
fn hiberella_auto_gen_test_433() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Hh.iZ.VT.t2.YX.Os.zx", "Hh.iZ.VT.t2.YX.Os.zx.y5.Qw.s7.Ii.hM");
}

#[test]
fn hiberella_auto_gen_test_434() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "i4.E1.cE.Vx.SY.yZ.T0.TX", "i4.E1.cE.Vx.SY.yZ.T0.TX.0q.to.1Q.XV");
}

#[test]
fn hiberella_auto_gen_test_435() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "eh.Fl.MW.49.qK.Rk.DD.iK.Vl", "eh.Fl.MW.49.qK.Rk.DD.iK.Vl.Nq.Kc.UE");
}

#[test]
fn hiberella_auto_gen_test_436() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "o8.WT.H4.Gk.OQ.8H.Mo.h9.td.bh", "o8.WT.H4.Gk.OQ.8H.Mo.h9.td.bh.kf.6X");
}

#[test]
fn hiberella_auto_gen_test_437() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "La.sJ.9t.76.99.KK.8J.0i.84.xc.9U", "La.sJ.9t.76.99.KK.8J.0i.84.xc.9U.cf");
}

#[test]
fn hiberella_auto_gen_test_438() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "P9.I7.sN.vG.Bk.ye.A8.zB.mC.Kv.Gl.dn", "P9.I7.sN.vG.Bk.ye.A8.zB.mC.Kv.Gl.dn");
}

#[test]
fn hiberella_auto_gen_test_439() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "2A", "2A.UU.9R.8q.V9.Io.Ra.dF.2r.DM.eh.oa.S8");
}

#[test]
fn hiberella_auto_gen_test_440() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "IZ.8b", "IZ.8b.8p.PV.7a.62.UY.qi.T1.yC.No.pI.rw");
}

#[test]
fn hiberella_auto_gen_test_441() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "os.DJ.CX", "os.DJ.CX.es.Ot.ZN.GW.0a.pj.21.tp.sW.Qh");
}

#[test]
fn hiberella_auto_gen_test_442() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "gG.hj.Hl.BQ", "gG.hj.Hl.BQ.Za.7x.jg.qt.3U.b4.VF.xd.m2");
}

#[test]
fn hiberella_auto_gen_test_443() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "rD.hK.AZ.6J.gY", "rD.hK.AZ.6J.gY.3H.vy.y2.Un.7Q.fv.ol.gu");
}

#[test]
fn hiberella_auto_gen_test_444() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "9r.jR.CA.bd.hB.nw", "9r.jR.CA.bd.hB.nw.DE.8D.ty.xl.Wa.Uj.hS");
}

#[test]
fn hiberella_auto_gen_test_445() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "8l.54.Ys.mR.T6.uF.TX", "8l.54.Ys.mR.T6.uF.TX.iv.bc.Hz.D3.te.LJ");
}

#[test]
fn hiberella_auto_gen_test_446() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "QE.uU.9U.Hq.Ir.77.8n.81", "QE.uU.9U.Hq.Ir.77.8n.81.uq.O4.ls.BR.C3");
}

#[test]
fn hiberella_auto_gen_test_447() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Ph.TY.lU.Je.F5.Qi.ry.WQ.Bx", "Ph.TY.lU.Je.F5.Qi.ry.WQ.Bx.OR.5R.E6.kZ");
}

#[test]
fn hiberella_auto_gen_test_448() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "rH.v5.3z.yf.Ho.yp.Ck.Pv.I0.2h", "rH.v5.3z.yf.Ho.yp.Ck.Pv.I0.2h.mV.ou.UN");
}

#[test]
fn hiberella_auto_gen_test_449() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Hz.7Q.tC.J0.Bb.58.JZ.wD.zn.l4.V9", "Hz.7Q.tC.J0.Bb.58.JZ.wD.zn.l4.V9.os.0u");
}

#[test]
fn hiberella_auto_gen_test_450() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "UY.1G.d0.l6.YK.6R.dt.w7.q5.2o.68.qe", "UY.1G.d0.l6.YK.6R.dt.w7.q5.2o.68.qe.p3");
}

#[test]
fn hiberella_auto_gen_test_451() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Un.yZ.Kx.Sj.T2.Oi.bm.Jn.6F.Hd.qk.bk.NF", "Un.yZ.Kx.Sj.T2.Oi.bm.Jn.6F.Hd.qk.bk.NF");
}

#[test]
fn hiberella_auto_gen_test_452() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Tz", "Tz.98.1N.us.Dm.lr.ZH.PH.S5.ef.Eh.oN.vI.2F");
}

#[test]
fn hiberella_auto_gen_test_453() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "2o.bj", "2o.bj.VT.MR.En.NR.gu.42.c7.Fn.h3.MW.l5.Yp");
}

#[test]
fn hiberella_auto_gen_test_454() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "xn.3E.0C", "xn.3E.0C.c6.Y0.Wb.ME.3O.nY.v4.MX.So.TL.34");
}

#[test]
fn hiberella_auto_gen_test_455() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "vq.5h.sg.mG", "vq.5h.sg.mG.pY.vw.Bs.aW.R1.FO.Xe.UC.mH.Mn");
}

#[test]
fn hiberella_auto_gen_test_456() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "P4.tM.P5.K3.Dy", "P4.tM.P5.K3.Dy.pE.3Y.Ou.am.NX.Ch.dr.NJ.yE");
}

#[test]
fn hiberella_auto_gen_test_457() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "5E.2q.p7.sE.nw.n9", "5E.2q.p7.sE.nw.n9.ZA.Vh.zn.ae.Sr.Dp.zg.fe");
}

#[test]
fn hiberella_auto_gen_test_458() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "IY.qT.5m.sp.c8.Cq.Ey", "IY.qT.5m.sp.c8.Cq.Ey.8S.LJ.sy.nN.Xt.C6.1n");
}

#[test]
fn hiberella_auto_gen_test_459() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "9S.yN.nU.hc.wB.sH.H6.Ku", "9S.yN.nU.hc.wB.sH.H6.Ku.1f.PD.ny.73.GH.iz");
}

#[test]
fn hiberella_auto_gen_test_460() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "TU.6b.uk.yR.3z.c4.6w.mH.nU", "TU.6b.uk.yR.3z.c4.6w.mH.nU.cV.NA.g7.db.jO");
}

#[test]
fn hiberella_auto_gen_test_461() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Vw.WU.cb.Yv.lV.8Z.2h.c6.7n.Kb", "Vw.WU.cb.Yv.lV.8Z.2h.c6.7n.Kb.Rd.4H.dA.PE");
}

#[test]
fn hiberella_auto_gen_test_462() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Ki.bU.mw.If.Cq.nH.s4.Cx.7j.yq.EA", "Ki.bU.mw.If.Cq.nH.s4.Cx.7j.yq.EA.mr.OO.l1");
}

#[test]
fn hiberella_auto_gen_test_463() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "e9.hP.6I.Mw.LE.mC.35.Xq.GN.2D.Ic.if", "e9.hP.6I.Mw.LE.mC.35.Xq.GN.2D.Ic.if.wx.fH");
}

#[test]
fn hiberella_auto_gen_test_464() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "a8.XL.wE.2T.5K.Xq.Ph.Vp.uX.G4.su.Wo.XA", "a8.XL.wE.2T.5K.Xq.Ph.Vp.uX.G4.su.Wo.XA.IB");
}

#[test]
fn hiberella_auto_gen_test_465() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "wk.bv.cy.uY.iy.ti.jv.wC.5E.jL.ht.oc.kS.bC", "wk.bv.cy.uY.iy.ti.jv.wC.5E.jL.ht.oc.kS.bC");
}

#[test]
fn hiberella_auto_gen_test_466() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "3C", "3C.Fg.PZ.yA.uE.Fu.m8.ze.eN.Wl.H3.w5.Mo.3J.CY");
}

#[test]
fn hiberella_auto_gen_test_467() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "R5.c6", "R5.c6.mG.ZN.HH.8g.uG.PD.CD.sn.aq.qG.TJ.oO.yK");
}

#[test]
fn hiberella_auto_gen_test_468() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "0g.cU.Jn", "0g.cU.Jn.bW.c4.7v.Iu.Or.mj.JU.op.Lv.RK.Cq.MR");
}

#[test]
fn hiberella_auto_gen_test_469() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "nZ.tX.Qm.Fv", "nZ.tX.Qm.Fv.Qp.bc.wk.ow.dg.cP.A4.Es.75.vu.OD");
}

#[test]
fn hiberella_auto_gen_test_470() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "iZ.IV.OC.3G.MN", "iZ.IV.OC.3G.MN.cS.7W.2L.Dv.ED.Vi.zk.BN.8l.sA");
}

#[test]
fn hiberella_auto_gen_test_471() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "pd.v5.uZ.nn.co.eP", "pd.v5.uZ.nn.co.eP.54.nh.qI.8D.3h.ow.Js.cX.D4");
}

#[test]
fn hiberella_auto_gen_test_472() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "9m.jb.oI.3c.iu.OD.Vm", "9m.jb.oI.3c.iu.OD.Vm.tE.6c.Az.qc.vr.KW.R0.wb");
}

#[test]
fn hiberella_auto_gen_test_473() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Ha.Y2.uY.qz.oX.a9.il.Yr", "Ha.Y2.uY.qz.oX.a9.il.Yr.d6.52.rR.9L.ve.0L.JF");
}

#[test]
fn hiberella_auto_gen_test_474() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "bq.vF.oh.vn.sC.jM.Db.bL.So", "bq.vF.oh.vn.sC.jM.Db.bL.So.Vg.Md.Jc.fW.EK.Nu");
}

#[test]
fn hiberella_auto_gen_test_475() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "WC.G9.6r.Zj.wh.Im.KY.to.X3.GE", "WC.G9.6r.Zj.wh.Im.KY.to.X3.GE.dh.J3.FR.W5.1J");
}

#[test]
fn hiberella_auto_gen_test_476() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "av.Mk.pK.xX.h9.eg.sv.yK.9l.7N.eU", "av.Mk.pK.xX.h9.eg.sv.yK.9l.7N.eU.Gg.YK.Jt.Nw");
}

#[test]
fn hiberella_auto_gen_test_477() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "od.uD.bw.lI.ix.ZT.cl.5u.zv.Kt.vb.3O", "od.uD.bw.lI.ix.ZT.cl.5u.zv.Kt.vb.3O.Ht.D9.hz");
}

#[test]
fn hiberella_auto_gen_test_478() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "eq.Tb.rG.zr.U4.P8.DH.9x.9i.h5.m3.d1.gA", "eq.Tb.rG.zr.U4.P8.DH.9x.9i.h5.m3.d1.gA.gV.fi");
}

#[test]
fn hiberella_auto_gen_test_479() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "jE.91.Zt.kA.vr.YQ.rI.Rn.c7.xV.oI.Ao.xz.Gg", "jE.91.Zt.kA.vr.YQ.rI.Rn.c7.xV.oI.Ao.xz.Gg.zb");
}

#[test]
fn hiberella_auto_gen_test_480() {
   const KEY_PARTITION_SIZE: usize = 6;
   const CT_PARTITION_SIZE: usize = 6;
   let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
   test_hibe_decrypt_ok(scheme, "Wr.GA.BX.b4.3w.zR.hJ.BW.Ae.8g.tR.nU.Al.aL.cP", "Wr.GA.BX.b4.3w.zR.hJ.BW.Ae.8g.tR.nU.Al.aL.cP");
}

#[test]
fn hiberella_auto_gen_test_481() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Qh",
         "Qh.v1",
         vec![String::from("v1")],
    );
}

#[test]
fn hiberella_auto_gen_test_482() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "zA",
         "zA.f1.xM",
         vec![String::from("f1"), String::from("xM")],
    );
}

#[test]
fn hiberella_auto_gen_test_483() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Fu.LR",
         "Fu.LR.Av",
         vec![String::from("Av")],
    );
}

#[test]
fn hiberella_auto_gen_test_484() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "VF",
         "VF.DZ.fa.HL",
         vec![String::from("DZ"), String::from("fa"), String::from("HL")],
    );
}

#[test]
fn hiberella_auto_gen_test_485() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "PJ.ug",
         "PJ.ug.O2.hT",
         vec![String::from("O2"), String::from("hT")],
    );
}

#[test]
fn hiberella_auto_gen_test_486() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "1J.k1.hH",
         "1J.k1.hH.Nx",
         vec![String::from("Nx")],
    );
}

#[test]
fn hiberella_auto_gen_test_487() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "ox",
         "ox.il.dw.ww.2F",
         vec![String::from("il"), String::from("dw"), String::from("ww"), String::from("2F")],
    );
}

#[test]
fn hiberella_auto_gen_test_488() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Tu.NE",
         "Tu.NE.b8.zq.Bf",
         vec![String::from("b8"), String::from("zq"), String::from("Bf")],
    );
}

#[test]
fn hiberella_auto_gen_test_489() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "2s.Wt.bG",
         "2s.Wt.bG.dq.kG",
         vec![String::from("dq"), String::from("kG")],
    );
}

#[test]
fn hiberella_auto_gen_test_490() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "69.yB.uZ.wH",
         "69.yB.uZ.wH.J6",
         vec![String::from("J6")],
    );
}

#[test]
fn hiberella_auto_gen_test_491() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "UH",
         "UH.Nq.Id.TC.G4.fr",
         vec![String::from("Nq"), String::from("Id"), String::from("TC"), String::from("G4"), String::from("fr")],
    );
}

#[test]
fn hiberella_auto_gen_test_492() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "CC.xy",
         "CC.xy.WG.bg.Ra.Wa",
         vec![String::from("WG"), String::from("bg"), String::from("Ra"), String::from("Wa")],
    );
}

#[test]
fn hiberella_auto_gen_test_493() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "dv.qV.oZ",
         "dv.qV.oZ.U6.z7.CX",
         vec![String::from("U6"), String::from("z7"), String::from("CX")],
    );
}

#[test]
fn hiberella_auto_gen_test_494() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "mq.4y.KA.Uu",
         "mq.4y.KA.Uu.hS.WD",
         vec![String::from("hS"), String::from("WD")],
    );
}

#[test]
fn hiberella_auto_gen_test_495() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Kj.fv.Tf.gn.Uo",
         "Kj.fv.Tf.gn.Uo.oz",
         vec![String::from("oz")],
    );
}

#[test]
fn hiberella_auto_gen_test_496() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "JR",
         "JR.rf.b6.1g.Nk.pT.IO",
         vec![String::from("rf"), String::from("b6"), String::from("1g"), String::from("Nk"), String::from("pT"), String::from("IO")],
    );
}

#[test]
fn hiberella_auto_gen_test_497() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "J6.Qk",
         "J6.Qk.H6.Ms.OP.tv.Po",
         vec![String::from("H6"), String::from("Ms"), String::from("OP"), String::from("tv"), String::from("Po")],
    );
}

#[test]
fn hiberella_auto_gen_test_498() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "2y.uL.MW",
         "2y.uL.MW.lY.67.cW.cn",
         vec![String::from("lY"), String::from("67"), String::from("cW"), String::from("cn")],
    );
}

#[test]
fn hiberella_auto_gen_test_499() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "qU.OL.sm.G5",
         "qU.OL.sm.G5.5Z.3T.rJ",
         vec![String::from("5Z"), String::from("3T"), String::from("rJ")],
    );
}

#[test]
fn hiberella_auto_gen_test_500() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "1F.rr.bZ.oh.00",
         "1F.rr.bZ.oh.00.ta.sX",
         vec![String::from("ta"), String::from("sX")],
    );
}

#[test]
fn hiberella_auto_gen_test_501() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Hl.3Z.EA.dQ.h6.Di",
         "Hl.3Z.EA.dQ.h6.Di.HE",
         vec![String::from("HE")],
    );
}

#[test]
fn hiberella_auto_gen_test_502() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "eU",
         "eU.ff.qz.7y.Zy.Bs.cc.ZL",
         vec![String::from("ff"), String::from("qz"), String::from("7y"), String::from("Zy"), String::from("Bs"), String::from("cc"), String::from("ZL")],
    );
}

#[test]
fn hiberella_auto_gen_test_503() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Dr.6Z",
         "Dr.6Z.YR.64.Qs.qI.Aa.op",
         vec![String::from("YR"), String::from("64"), String::from("Qs"), String::from("qI"), String::from("Aa"), String::from("op")],
    );
}

#[test]
fn hiberella_auto_gen_test_504() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "3L.E0.hU",
         "3L.E0.hU.lt.lr.5f.L7.A5",
         vec![String::from("lt"), String::from("lr"), String::from("5f"), String::from("L7"), String::from("A5")],
    );
}

#[test]
fn hiberella_auto_gen_test_505() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "QP.aA.G4.3q",
         "QP.aA.G4.3q.it.Fh.z3.RF",
         vec![String::from("it"), String::from("Fh"), String::from("z3"), String::from("RF")],
    );
}

#[test]
fn hiberella_auto_gen_test_506() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "gp.jb.h1.Je.bf",
         "gp.jb.h1.Je.bf.z3.RA.OU",
         vec![String::from("z3"), String::from("RA"), String::from("OU")],
    );
}

#[test]
fn hiberella_auto_gen_test_507() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "ZN.Cc.88.uw.FN.KQ",
         "ZN.Cc.88.uw.FN.KQ.VH.p6",
         vec![String::from("VH"), String::from("p6")],
    );
}

#[test]
fn hiberella_auto_gen_test_508() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "VB.le.d2.Bd.US.Bf.sZ",
         "VB.le.d2.Bd.US.Bf.sZ.Wi",
         vec![String::from("Wi")],
    );
}

#[test]
fn hiberella_auto_gen_test_509() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "95",
         "95.ho.hs.gb.N8.sj.hN.XB.uE",
         vec![String::from("ho"), String::from("hs"), String::from("gb"), String::from("N8"), String::from("sj"), String::from("hN"), String::from("XB"), String::from("uE")],
    );
}

#[test]
fn hiberella_auto_gen_test_510() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Ac.yB",
         "Ac.yB.lU.At.rO.2Q.MG.qy.3U",
         vec![String::from("lU"), String::from("At"), String::from("rO"), String::from("2Q"), String::from("MG"), String::from("qy"), String::from("3U")],
    );
}

#[test]
fn hiberella_auto_gen_test_511() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "QC.7w.jz",
         "QC.7w.jz.5c.de.jH.82.nC.8q",
         vec![String::from("5c"), String::from("de"), String::from("jH"), String::from("82"), String::from("nC"), String::from("8q")],
    );
}

#[test]
fn hiberella_auto_gen_test_512() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "f2.VD.AG.vu",
         "f2.VD.AG.vu.OA.pr.4U.v2.8P",
         vec![String::from("OA"), String::from("pr"), String::from("4U"), String::from("v2"), String::from("8P")],
    );
}

#[test]
fn hiberella_auto_gen_test_513() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "0d.Wq.hF.yM.jX",
         "0d.Wq.hF.yM.jX.uU.BJ.kH.T2",
         vec![String::from("uU"), String::from("BJ"), String::from("kH"), String::from("T2")],
    );
}

#[test]
fn hiberella_auto_gen_test_514() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "83.qi.Di.fy.DW.Py",
         "83.qi.Di.fy.DW.Py.YI.UL.k7",
         vec![String::from("YI"), String::from("UL"), String::from("k7")],
    );
}

#[test]
fn hiberella_auto_gen_test_515() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "et.wc.zM.EP.qR.Tz.r9",
         "et.wc.zM.EP.qR.Tz.r9.jV.nu",
         vec![String::from("jV"), String::from("nu")],
    );
}

#[test]
fn hiberella_auto_gen_test_516() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "6t.Eq.Nj.3A.OK.hp.jo.fW",
         "6t.Eq.Nj.3A.OK.hp.jo.fW.zM",
         vec![String::from("zM")],
    );
}

#[test]
fn hiberella_auto_gen_test_517() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "uT",
         "uT.TV.3Q.Jz.MT.TA.AG.AO.vZ.n8",
         vec![String::from("TV"), String::from("3Q"), String::from("Jz"), String::from("MT"), String::from("TA"), String::from("AG"), String::from("AO"), String::from("vZ"), String::from("n8")],
    );
}

#[test]
fn hiberella_auto_gen_test_518() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Pg.rI",
         "Pg.rI.js.eO.TT.JC.L3.k6.n8.AS",
         vec![String::from("js"), String::from("eO"), String::from("TT"), String::from("JC"), String::from("L3"), String::from("k6"), String::from("n8"), String::from("AS")],
    );
}

#[test]
fn hiberella_auto_gen_test_519() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Zs.Cc.kT",
         "Zs.Cc.kT.KJ.Nu.Wk.LG.gx.Y6.az",
         vec![String::from("KJ"), String::from("Nu"), String::from("Wk"), String::from("LG"), String::from("gx"), String::from("Y6"), String::from("az")],
    );
}

#[test]
fn hiberella_auto_gen_test_520() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "kY.Qn.NH.7G",
         "kY.Qn.NH.7G.mc.3P.31.qE.iY.rf",
         vec![String::from("mc"), String::from("3P"), String::from("31"), String::from("qE"), String::from("iY"), String::from("rf")],
    );
}

#[test]
fn hiberella_auto_gen_test_521() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "5i.OX.fW.yb.dn",
         "5i.OX.fW.yb.dn.BI.Nx.5c.Ee.Fl",
         vec![String::from("BI"), String::from("Nx"), String::from("5c"), String::from("Ee"), String::from("Fl")],
    );
}

#[test]
fn hiberella_auto_gen_test_522() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "rv.ZI.mD.S2.HZ.Lm",
         "rv.ZI.mD.S2.HZ.Lm.K3.9v.OB.Eq",
         vec![String::from("K3"), String::from("9v"), String::from("OB"), String::from("Eq")],
    );
}

#[test]
fn hiberella_auto_gen_test_523() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "q4.cQ.bA.ko.SU.va.JZ",
         "q4.cQ.bA.ko.SU.va.JZ.RE.dV.6l",
         vec![String::from("RE"), String::from("dV"), String::from("6l")],
    );
}

#[test]
fn hiberella_auto_gen_test_524() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Gn.JU.sR.KC.Lo.pQ.di.Rw",
         "Gn.JU.sR.KC.Lo.pQ.di.Rw.qW.Qj",
         vec![String::from("qW"), String::from("Qj")],
    );
}

#[test]
fn hiberella_auto_gen_test_525() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Rd.Kn.dT.dd.NW.gQ.7n.dN.dS",
         "Rd.Kn.dT.dd.NW.gQ.7n.dN.dS.Ze",
         vec![String::from("Ze")],
    );
}

#[test]
fn hiberella_auto_gen_test_526() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "qK",
         "qK.Z2.uQ.Nt.bJ.b6.Ka.uz.db.Ls.VV",
         vec![String::from("Z2"), String::from("uQ"), String::from("Nt"), String::from("bJ"), String::from("b6"), String::from("Ka"), String::from("uz"), String::from("db"), String::from("Ls"), String::from("VV")],
    );
}

#[test]
fn hiberella_auto_gen_test_527() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "oR.LQ",
         "oR.LQ.tg.nC.ES.RP.N6.vG.RG.oR.Nn",
         vec![String::from("tg"), String::from("nC"), String::from("ES"), String::from("RP"), String::from("N6"), String::from("vG"), String::from("RG"), String::from("oR"), String::from("Nn")],
    );
}

#[test]
fn hiberella_auto_gen_test_528() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "NK.Wr.Kn",
         "NK.Wr.Kn.kq.t7.gt.LW.eo.qA.s3.sQ",
         vec![String::from("kq"), String::from("t7"), String::from("gt"), String::from("LW"), String::from("eo"), String::from("qA"), String::from("s3"), String::from("sQ")],
    );
}

#[test]
fn hiberella_auto_gen_test_529() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "F9.1W.OJ.eS",
         "F9.1W.OJ.eS.XL.gJ.Id.5i.5V.gb.sN",
         vec![String::from("XL"), String::from("gJ"), String::from("Id"), String::from("5i"), String::from("5V"), String::from("gb"), String::from("sN")],
    );
}

#[test]
fn hiberella_auto_gen_test_530() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "U6.7F.YP.0e.2I",
         "U6.7F.YP.0e.2I.vx.EH.84.OW.AK.cj",
         vec![String::from("vx"), String::from("EH"), String::from("84"), String::from("OW"), String::from("AK"), String::from("cj")],
    );
}

#[test]
fn hiberella_auto_gen_test_531() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "9V.lL.I5.Wb.Tb.5c",
         "9V.lL.I5.Wb.Tb.5c.KU.lU.qZ.lg.AE",
         vec![String::from("KU"), String::from("lU"), String::from("qZ"), String::from("lg"), String::from("AE")],
    );
}

#[test]
fn hiberella_auto_gen_test_532() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "gy.Hp.e8.fh.GN.TG.d4",
         "gy.Hp.e8.fh.GN.TG.d4.DI.CJ.sI.Js",
         vec![String::from("DI"), String::from("CJ"), String::from("sI"), String::from("Js")],
    );
}

#[test]
fn hiberella_auto_gen_test_533() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "xk.7Y.9z.SV.bS.ZN.T5.29",
         "xk.7Y.9z.SV.bS.ZN.T5.29.7c.KK.w0",
         vec![String::from("7c"), String::from("KK"), String::from("w0")],
    );
}

#[test]
fn hiberella_auto_gen_test_534() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "u1.iU.P7.v1.8A.uj.gU.Pm.XW",
         "u1.iU.P7.v1.8A.uj.gU.Pm.XW.9a.1M",
         vec![String::from("9a"), String::from("1M")],
    );
}

#[test]
fn hiberella_auto_gen_test_535() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Hw.XF.Ba.g2.PO.Qw.X5.ku.b6.V9",
         "Hw.XF.Ba.g2.PO.Qw.X5.ku.b6.V9.k6",
         vec![String::from("k6")],
    );
}

#[test]
fn hiberella_auto_gen_test_536() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "0p",
         "0p.o6.AD.Sc.ES.eM.ol.uj.8q.vo.VV.0f",
         vec![String::from("o6"), String::from("AD"), String::from("Sc"), String::from("ES"), String::from("eM"), String::from("ol"), String::from("uj"), String::from("8q"), String::from("vo"), String::from("VV"), String::from("0f")],
    );
}

#[test]
fn hiberella_auto_gen_test_537() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "zw.4W",
         "zw.4W.as.bH.81.lJ.Uu.88.C5.dh.Ge.aR",
         vec![String::from("as"), String::from("bH"), String::from("81"), String::from("lJ"), String::from("Uu"), String::from("88"), String::from("C5"), String::from("dh"), String::from("Ge"), String::from("aR")],
    );
}

#[test]
fn hiberella_auto_gen_test_538() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Ep.7G.Hh",
         "Ep.7G.Hh.Hr.Ig.Ns.Ew.js.Ke.sz.SU.pr",
         vec![String::from("Hr"), String::from("Ig"), String::from("Ns"), String::from("Ew"), String::from("js"), String::from("Ke"), String::from("sz"), String::from("SU"), String::from("pr")],
    );
}

#[test]
fn hiberella_auto_gen_test_539() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "qn.bE.rL.iX",
         "qn.bE.rL.iX.pI.yw.XT.3o.NS.7a.cZ.jA",
         vec![String::from("pI"), String::from("yw"), String::from("XT"), String::from("3o"), String::from("NS"), String::from("7a"), String::from("cZ"), String::from("jA")],
    );
}

#[test]
fn hiberella_auto_gen_test_540() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "vK.1s.WI.e8.IC",
         "vK.1s.WI.e8.IC.sz.t1.Xr.sT.IV.Jj.kM",
         vec![String::from("sz"), String::from("t1"), String::from("Xr"), String::from("sT"), String::from("IV"), String::from("Jj"), String::from("kM")],
    );
}

#[test]
fn hiberella_auto_gen_test_541() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "tR.FX.wh.jl.OO.Wg",
         "tR.FX.wh.jl.OO.Wg.u5.q2.eY.Yl.q0.ez",
         vec![String::from("u5"), String::from("q2"), String::from("eY"), String::from("Yl"), String::from("q0"), String::from("ez")],
    );
}

#[test]
fn hiberella_auto_gen_test_542() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "dN.PS.zx.uo.r8.4R.UL",
         "dN.PS.zx.uo.r8.4R.UL.F9.Bl.m7.IF.P9",
         vec![String::from("F9"), String::from("Bl"), String::from("m7"), String::from("IF"), String::from("P9")],
    );
}

#[test]
fn hiberella_auto_gen_test_543() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "n7.Si.Di.zz.Dp.dH.u0.Of",
         "n7.Si.Di.zz.Dp.dH.u0.Of.Fl.et.V2.Yp",
         vec![String::from("Fl"), String::from("et"), String::from("V2"), String::from("Yp")],
    );
}

#[test]
fn hiberella_auto_gen_test_544() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Gz.bA.CO.5w.tr.gB.hm.GO.ac",
         "Gz.bA.CO.5w.tr.gB.hm.GO.ac.g7.ZP.U2",
         vec![String::from("g7"), String::from("ZP"), String::from("U2")],
    );
}

#[test]
fn hiberella_auto_gen_test_545() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Kk.hl.UG.oo.KU.6o.Le.f6.fh.SP",
         "Kk.hl.UG.oo.KU.6o.Le.f6.fh.SP.II.ta",
         vec![String::from("II"), String::from("ta")],
    );
}

#[test]
fn hiberella_auto_gen_test_546() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "R0.0V.6S.cc.bD.qx.mG.Jz.RS.2W.40",
         "R0.0V.6S.cc.bD.qx.mG.Jz.RS.2W.40.pj",
         vec![String::from("pj")],
    );
}

#[test]
fn hiberella_auto_gen_test_547() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "4u",
         "4u.J8.Vk.xx.Cy.ef.GX.Fd.S8.Kp.AR.w3.lN",
         vec![String::from("J8"), String::from("Vk"), String::from("xx"), String::from("Cy"), String::from("ef"), String::from("GX"), String::from("Fd"), String::from("S8"), String::from("Kp"), String::from("AR"), String::from("w3"), String::from("lN")],
    );
}

#[test]
fn hiberella_auto_gen_test_548() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "ow.9R",
         "ow.9R.L6.5Z.LA.zC.OC.CG.FF.qH.fI.Z0.th",
         vec![String::from("L6"), String::from("5Z"), String::from("LA"), String::from("zC"), String::from("OC"), String::from("CG"), String::from("FF"), String::from("qH"), String::from("fI"), String::from("Z0"), String::from("th")],
    );
}

#[test]
fn hiberella_auto_gen_test_549() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "dl.hB.RH",
         "dl.hB.RH.UW.2B.VO.u8.l6.F2.jJ.ma.e8.JX",
         vec![String::from("UW"), String::from("2B"), String::from("VO"), String::from("u8"), String::from("l6"), String::from("F2"), String::from("jJ"), String::from("ma"), String::from("e8"), String::from("JX")],
    );
}

#[test]
fn hiberella_auto_gen_test_550() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "OG.Ds.Yl.st",
         "OG.Ds.Yl.st.Z0.23.AH.qb.rF.92.YR.b3.ZZ",
         vec![String::from("Z0"), String::from("23"), String::from("AH"), String::from("qb"), String::from("rF"), String::from("92"), String::from("YR"), String::from("b3"), String::from("ZZ")],
    );
}

#[test]
fn hiberella_auto_gen_test_551() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "cU.lz.Co.VS.ax",
         "cU.lz.Co.VS.ax.mF.bf.pJ.Od.0D.DT.80.Ad",
         vec![String::from("mF"), String::from("bf"), String::from("pJ"), String::from("Od"), String::from("0D"), String::from("DT"), String::from("80"), String::from("Ad")],
    );
}

#[test]
fn hiberella_auto_gen_test_552() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "kk.dG.X5.FV.cK.bt",
         "kk.dG.X5.FV.cK.bt.nA.Fx.bD.cm.fh.OQ.mw",
         vec![String::from("nA"), String::from("Fx"), String::from("bD"), String::from("cm"), String::from("fh"), String::from("OQ"), String::from("mw")],
    );
}

#[test]
fn hiberella_auto_gen_test_553() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "4h.ba.ME.r5.Lc.0H.Nr",
         "4h.ba.ME.r5.Lc.0H.Nr.XF.Xv.uv.FI.39.fe",
         vec![String::from("XF"), String::from("Xv"), String::from("uv"), String::from("FI"), String::from("39"), String::from("fe")],
    );
}

#[test]
fn hiberella_auto_gen_test_554() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Q1.Kb.yW.Gd.IG.4j.5z.sr",
         "Q1.Kb.yW.Gd.IG.4j.5z.sr.DC.cO.MB.8t.7C",
         vec![String::from("DC"), String::from("cO"), String::from("MB"), String::from("8t"), String::from("7C")],
    );
}

#[test]
fn hiberella_auto_gen_test_555() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Ga.my.Xh.Hn.NG.IU.Ia.VK.pz",
         "Ga.my.Xh.Hn.NG.IU.Ia.VK.pz.QC.KL.jS.Qq",
         vec![String::from("QC"), String::from("KL"), String::from("jS"), String::from("Qq")],
    );
}

#[test]
fn hiberella_auto_gen_test_556() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "ec.hM.nD.wD.Yh.HA.p9.k1.v5.Eh",
         "ec.hM.nD.wD.Yh.HA.p9.k1.v5.Eh.8N.R8.Zd",
         vec![String::from("8N"), String::from("R8"), String::from("Zd")],
    );
}

#[test]
fn hiberella_auto_gen_test_557() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "08.5e.am.Nn.XH.qx.LC.cC.ys.kT.4a",
         "08.5e.am.Nn.XH.qx.LC.cC.ys.kT.4a.x3.bJ",
         vec![String::from("x3"), String::from("bJ")],
    );
}

#[test]
fn hiberella_auto_gen_test_558() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "91.U9.Mt.Yo.5b.wV.Hk.0A.DD.yY.sd.Da",
         "91.U9.Mt.Yo.5b.wV.Hk.0A.DD.yY.sd.Da.WH",
         vec![String::from("WH")],
    );
}

#[test]
fn hiberella_auto_gen_test_559() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "uq",
         "uq.Sh.GV.7K.eC.1p.XF.UK.1U.tt.Wq.FG.1i.vo",
         vec![String::from("Sh"), String::from("GV"), String::from("7K"), String::from("eC"), String::from("1p"), String::from("XF"), String::from("UK"), String::from("1U"), String::from("tt"), String::from("Wq"), String::from("FG"), String::from("1i"), String::from("vo")],
    );
}

#[test]
fn hiberella_auto_gen_test_560() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "YQ.z3",
         "YQ.z3.vN.3J.o2.hR.67.Vs.EE.dw.sV.df.ck.RL",
         vec![String::from("vN"), String::from("3J"), String::from("o2"), String::from("hR"), String::from("67"), String::from("Vs"), String::from("EE"), String::from("dw"), String::from("sV"), String::from("df"), String::from("ck"), String::from("RL")],
    );
}

#[test]
fn hiberella_auto_gen_test_561() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "1b.hK.Km",
         "1b.hK.Km.Gd.QZ.nI.QO.Oa.gq.mT.BN.5e.kq.jL",
         vec![String::from("Gd"), String::from("QZ"), String::from("nI"), String::from("QO"), String::from("Oa"), String::from("gq"), String::from("mT"), String::from("BN"), String::from("5e"), String::from("kq"), String::from("jL")],
    );
}

#[test]
fn hiberella_auto_gen_test_562() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "TS.67.eC.8M",
         "TS.67.eC.8M.CP.Rz.Xs.kU.rd.9G.pr.6O.bV.VL",
         vec![String::from("CP"), String::from("Rz"), String::from("Xs"), String::from("kU"), String::from("rd"), String::from("9G"), String::from("pr"), String::from("6O"), String::from("bV"), String::from("VL")],
    );
}

#[test]
fn hiberella_auto_gen_test_563() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "qT.p1.xs.sU.oT",
         "qT.p1.xs.sU.oT.Zk.QW.5w.3c.bj.Kv.8u.jb.4u",
         vec![String::from("Zk"), String::from("QW"), String::from("5w"), String::from("3c"), String::from("bj"), String::from("Kv"), String::from("8u"), String::from("jb"), String::from("4u")],
    );
}

#[test]
fn hiberella_auto_gen_test_564() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Re.j8.N5.jB.fD.tW",
         "Re.j8.N5.jB.fD.tW.Nk.r0.tk.P0.W8.6a.bq.3j",
         vec![String::from("Nk"), String::from("r0"), String::from("tk"), String::from("P0"), String::from("W8"), String::from("6a"), String::from("bq"), String::from("3j")],
    );
}

#[test]
fn hiberella_auto_gen_test_565() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "kQ.Hl.Nj.ws.Ig.b5.PL",
         "kQ.Hl.Nj.ws.Ig.b5.PL.sB.2h.qd.mO.xL.eL.P5",
         vec![String::from("sB"), String::from("2h"), String::from("qd"), String::from("mO"), String::from("xL"), String::from("eL"), String::from("P5")],
    );
}

#[test]
fn hiberella_auto_gen_test_566() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "dG.yV.i4.3v.2z.Iw.tq.yW",
         "dG.yV.i4.3v.2z.Iw.tq.yW.IW.V0.cG.Vg.re.BJ",
         vec![String::from("IW"), String::from("V0"), String::from("cG"), String::from("Vg"), String::from("re"), String::from("BJ")],
    );
}

#[test]
fn hiberella_auto_gen_test_567() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "T6.nl.GV.Bo.hK.Gc.RF.1c.QQ",
         "T6.nl.GV.Bo.hK.Gc.RF.1c.QQ.w0.NI.N8.Dv.hH",
         vec![String::from("w0"), String::from("NI"), String::from("N8"), String::from("Dv"), String::from("hH")],
    );
}

#[test]
fn hiberella_auto_gen_test_568() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "am.7o.NV.2K.TL.Vp.oa.hi.yC.8p",
         "am.7o.NV.2K.TL.Vp.oa.hi.yC.8p.Ce.LO.sQ.y7",
         vec![String::from("Ce"), String::from("LO"), String::from("sQ"), String::from("y7")],
    );
}

#[test]
fn hiberella_auto_gen_test_569() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "nw.RQ.cU.uw.ma.Gw.86.jj.4e.R2.bz",
         "nw.RQ.cU.uw.ma.Gw.86.jj.4e.R2.bz.rT.Zk.lm",
         vec![String::from("rT"), String::from("Zk"), String::from("lm")],
    );
}

#[test]
fn hiberella_auto_gen_test_570() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "6f.h7.08.Dq.By.3D.wz.3U.eK.y8.A8.dY",
         "6f.h7.08.Dq.By.3D.wz.3U.eK.y8.A8.dY.Jk.ZS",
         vec![String::from("Jk"), String::from("ZS")],
    );
}

#[test]
fn hiberella_auto_gen_test_571() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "2Z.Cm.tI.1Q.Zi.hr.Zk.Pj.cB.EV.eM.0J.uB",
         "2Z.Cm.tI.1Q.Zi.hr.Zk.Pj.cB.EV.eM.0J.uB.fa",
         vec![String::from("fa")],
    );
}

#[test]
fn hiberella_auto_gen_test_572() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "oe",
         "oe.4r.cO.Ar.pE.VM.a7.aa.M4.aE.OV.pq.ri.QE.zy",
         vec![String::from("4r"), String::from("cO"), String::from("Ar"), String::from("pE"), String::from("VM"), String::from("a7"), String::from("aa"), String::from("M4"), String::from("aE"), String::from("OV"), String::from("pq"), String::from("ri"), String::from("QE"), String::from("zy")],
    );
}

#[test]
fn hiberella_auto_gen_test_573() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "1b.NF",
         "1b.NF.2z.Q6.tJ.v9.ea.P6.W8.NT.6X.yL.qj.RR.wu",
         vec![String::from("2z"), String::from("Q6"), String::from("tJ"), String::from("v9"), String::from("ea"), String::from("P6"), String::from("W8"), String::from("NT"), String::from("6X"), String::from("yL"), String::from("qj"), String::from("RR"), String::from("wu")],
    );
}

#[test]
fn hiberella_auto_gen_test_574() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "62.G7.sR",
         "62.G7.sR.Mw.t4.gQ.VY.7P.Ls.H6.2Z.G7.2V.qS.rX",
         vec![String::from("Mw"), String::from("t4"), String::from("gQ"), String::from("VY"), String::from("7P"), String::from("Ls"), String::from("H6"), String::from("2Z"), String::from("G7"), String::from("2V"), String::from("qS"), String::from("rX")],
    );
}

#[test]
fn hiberella_auto_gen_test_575() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "88.Dg.0k.zr",
         "88.Dg.0k.zr.Y7.ge.KE.Rl.Jf.wm.NU.Te.EK.3H.XB",
         vec![String::from("Y7"), String::from("ge"), String::from("KE"), String::from("Rl"), String::from("Jf"), String::from("wm"), String::from("NU"), String::from("Te"), String::from("EK"), String::from("3H"), String::from("XB")],
    );
}

#[test]
fn hiberella_auto_gen_test_576() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Qm.Ro.P4.ql.Pi",
         "Qm.Ro.P4.ql.Pi.E0.HQ.hs.WX.po.17.eR.zO.Ug.ke",
         vec![String::from("E0"), String::from("HQ"), String::from("hs"), String::from("WX"), String::from("po"), String::from("17"), String::from("eR"), String::from("zO"), String::from("Ug"), String::from("ke")],
    );
}

#[test]
fn hiberella_auto_gen_test_577() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Is.hE.2E.ZT.Uf.Mk",
         "Is.hE.2E.ZT.Uf.Mk.tu.Zk.XQ.ay.Gr.vc.Pc.8w.OU",
         vec![String::from("tu"), String::from("Zk"), String::from("XQ"), String::from("ay"), String::from("Gr"), String::from("vc"), String::from("Pc"), String::from("8w"), String::from("OU")],
    );
}

#[test]
fn hiberella_auto_gen_test_578() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Rg.V0.av.BW.as.on.iH",
         "Rg.V0.av.BW.as.on.iH.Tj.1m.WD.i3.6A.7Q.D8.gl",
         vec![String::from("Tj"), String::from("1m"), String::from("WD"), String::from("i3"), String::from("6A"), String::from("7Q"), String::from("D8"), String::from("gl")],
    );
}

#[test]
fn hiberella_auto_gen_test_579() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "UR.Pg.dr.ne.KQ.TF.tg.P5",
         "UR.Pg.dr.ne.KQ.TF.tg.P5.PF.Dj.eC.ar.Wg.RZ.Mf",
         vec![String::from("PF"), String::from("Dj"), String::from("eC"), String::from("ar"), String::from("Wg"), String::from("RZ"), String::from("Mf")],
    );
}

#[test]
fn hiberella_auto_gen_test_580() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "fP.CL.g9.0Y.Kb.1T.RW.ja.3n",
         "fP.CL.g9.0Y.Kb.1T.RW.ja.3n.Qt.1D.ii.9b.hg.L4",
         vec![String::from("Qt"), String::from("1D"), String::from("ii"), String::from("9b"), String::from("hg"), String::from("L4")],
    );
}

#[test]
fn hiberella_auto_gen_test_581() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Y9.qc.C7.26.M7.EZ.8U.1h.sN.QG",
         "Y9.qc.C7.26.M7.EZ.8U.1h.sN.QG.vP.vQ.a7.4M.U6",
         vec![String::from("vP"), String::from("vQ"), String::from("a7"), String::from("4M"), String::from("U6")],
    );
}

#[test]
fn hiberella_auto_gen_test_582() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "hx.qN.nu.aF.sj.02.qM.qA.9q.Rs.lK",
         "hx.qN.nu.aF.sj.02.qM.qA.9q.Rs.lK.se.Pk.Pw.IJ",
         vec![String::from("se"), String::from("Pk"), String::from("Pw"), String::from("IJ")],
    );
}

#[test]
fn hiberella_auto_gen_test_583() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "qR.Qb.Gq.hL.6O.us.xi.Wh.lP.6b.A2.th",
         "qR.Qb.Gq.hL.6O.us.xi.Wh.lP.6b.A2.th.43.BR.zy",
         vec![String::from("43"), String::from("BR"), String::from("zy")],
    );
}

#[test]
fn hiberella_auto_gen_test_584() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "LJ.FF.0Z.u3.pW.1e.tv.Y1.sM.do.ld.8i.Z8",
         "LJ.FF.0Z.u3.pW.1e.tv.Y1.sM.do.ld.8i.Z8.N5.4e",
         vec![String::from("N5"), String::from("4e")],
    );
}

#[test]
fn hiberella_auto_gen_test_585() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "eH.K9.ar.JG.ah.Sa.HV.QF.zq.XI.QN.bI.gX.nt",
         "eH.K9.ar.JG.ah.Sa.HV.QF.zq.XI.QN.bI.gX.nt.YU",
         vec![String::from("YU")],
    );
}

#[test]
fn hiberella_auto_gen_test_586() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "fF",
         "fF.3V",
         vec![String::from("3V")],
    );
}

#[test]
fn hiberella_auto_gen_test_587() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "dK",
         "dK.gj.bU",
         vec![String::from("gj"), String::from("bU")],
    );
}

#[test]
fn hiberella_auto_gen_test_588() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "vT.sD",
         "vT.sD.Fx",
         vec![String::from("Fx")],
    );
}

#[test]
fn hiberella_auto_gen_test_589() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "mE",
         "mE.1z.WR.L9",
         vec![String::from("1z"), String::from("WR"), String::from("L9")],
    );
}

#[test]
fn hiberella_auto_gen_test_590() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Oi.HC",
         "Oi.HC.CS.b8",
         vec![String::from("CS"), String::from("b8")],
    );
}

#[test]
fn hiberella_auto_gen_test_591() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "De.6U.XK",
         "De.6U.XK.8b",
         vec![String::from("8b")],
    );
}

#[test]
fn hiberella_auto_gen_test_592() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "vK",
         "vK.uT.JH.Ej.zw",
         vec![String::from("uT"), String::from("JH"), String::from("Ej"), String::from("zw")],
    );
}

#[test]
fn hiberella_auto_gen_test_593() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "hd.ao",
         "hd.ao.VG.oD.ek",
         vec![String::from("VG"), String::from("oD"), String::from("ek")],
    );
}

#[test]
fn hiberella_auto_gen_test_594() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "js.cI.G0",
         "js.cI.G0.HB.32",
         vec![String::from("HB"), String::from("32")],
    );
}

#[test]
fn hiberella_auto_gen_test_595() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "GU.9t.AQ.j1",
         "GU.9t.AQ.j1.5B",
         vec![String::from("5B")],
    );
}

#[test]
fn hiberella_auto_gen_test_596() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "s6",
         "s6.Pi.qE.pz.Zn.cI",
         vec![String::from("Pi"), String::from("qE"), String::from("pz"), String::from("Zn"), String::from("cI")],
    );
}

#[test]
fn hiberella_auto_gen_test_597() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "J9.Ls",
         "J9.Ls.IV.QJ.XC.aa",
         vec![String::from("IV"), String::from("QJ"), String::from("XC"), String::from("aa")],
    );
}

#[test]
fn hiberella_auto_gen_test_598() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "F7.fm.fq",
         "F7.fm.fq.li.2u.1q",
         vec![String::from("li"), String::from("2u"), String::from("1q")],
    );
}

#[test]
fn hiberella_auto_gen_test_599() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "jH.8P.I1.dy",
         "jH.8P.I1.dy.su.Jq",
         vec![String::from("su"), String::from("Jq")],
    );
}

#[test]
fn hiberella_auto_gen_test_600() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "z7.JI.3E.VE.0T",
         "z7.JI.3E.VE.0T.4Y",
         vec![String::from("4Y")],
    );
}

#[test]
fn hiberella_auto_gen_test_601() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "NR",
         "NR.En.nA.rk.de.VI.fX",
         vec![String::from("En"), String::from("nA"), String::from("rk"), String::from("de"), String::from("VI"), String::from("fX")],
    );
}

#[test]
fn hiberella_auto_gen_test_602() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "8i.aa",
         "8i.aa.bJ.cH.3n.zt.2B",
         vec![String::from("bJ"), String::from("cH"), String::from("3n"), String::from("zt"), String::from("2B")],
    );
}

#[test]
fn hiberella_auto_gen_test_603() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "ml.sn.k2",
         "ml.sn.k2.Kt.sx.dQ.Ni",
         vec![String::from("Kt"), String::from("sx"), String::from("dQ"), String::from("Ni")],
    );
}

#[test]
fn hiberella_auto_gen_test_604() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "d0.y6.fz.hQ",
         "d0.y6.fz.hQ.0M.hl.rK",
         vec![String::from("0M"), String::from("hl"), String::from("rK")],
    );
}

#[test]
fn hiberella_auto_gen_test_605() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Q1.UX.Wu.2a.DY",
         "Q1.UX.Wu.2a.DY.L4.ff",
         vec![String::from("L4"), String::from("ff")],
    );
}

#[test]
fn hiberella_auto_gen_test_606() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "gO.vd.dz.LR.HZ.rF",
         "gO.vd.dz.LR.HZ.rF.lM",
         vec![String::from("lM")],
    );
}

#[test]
fn hiberella_auto_gen_test_607() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "RB",
         "RB.q6.gY.YP.LP.EY.en.uH",
         vec![String::from("q6"), String::from("gY"), String::from("YP"), String::from("LP"), String::from("EY"), String::from("en"), String::from("uH")],
    );
}

#[test]
fn hiberella_auto_gen_test_608() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "z7.L7",
         "z7.L7.4O.sk.DH.uC.vr.rE",
         vec![String::from("4O"), String::from("sk"), String::from("DH"), String::from("uC"), String::from("vr"), String::from("rE")],
    );
}

#[test]
fn hiberella_auto_gen_test_609() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "OS.Bh.uz",
         "OS.Bh.uz.lL.4s.5J.zj.TX",
         vec![String::from("lL"), String::from("4s"), String::from("5J"), String::from("zj"), String::from("TX")],
    );
}

#[test]
fn hiberella_auto_gen_test_610() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Bd.hF.j3.15",
         "Bd.hF.j3.15.Mk.TV.GE.Pi",
         vec![String::from("Mk"), String::from("TV"), String::from("GE"), String::from("Pi")],
    );
}

#[test]
fn hiberella_auto_gen_test_611() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "4D.br.r3.Bl.QC",
         "4D.br.r3.Bl.QC.im.eC.Fe",
         vec![String::from("im"), String::from("eC"), String::from("Fe")],
    );
}

#[test]
fn hiberella_auto_gen_test_612() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "zu.mm.Zn.EC.X0.Dh",
         "zu.mm.Zn.EC.X0.Dh.f7.UR",
         vec![String::from("f7"), String::from("UR")],
    );
}

#[test]
fn hiberella_auto_gen_test_613() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "HL.qb.Yr.az.Np.BD.Fv",
         "HL.qb.Yr.az.Np.BD.Fv.Zn",
         vec![String::from("Zn")],
    );
}

#[test]
fn hiberella_auto_gen_test_614() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "hA",
         "hA.yk.fP.Tb.Kr.87.un.Sv.XB",
         vec![String::from("yk"), String::from("fP"), String::from("Tb"), String::from("Kr"), String::from("87"), String::from("un"), String::from("Sv"), String::from("XB")],
    );
}

#[test]
fn hiberella_auto_gen_test_615() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "GZ.mc",
         "GZ.mc.aO.8w.0H.yA.C0.aV.kO",
         vec![String::from("aO"), String::from("8w"), String::from("0H"), String::from("yA"), String::from("C0"), String::from("aV"), String::from("kO")],
    );
}

#[test]
fn hiberella_auto_gen_test_616() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "sy.P2.PV",
         "sy.P2.PV.SR.JQ.wH.OR.uv.Tf",
         vec![String::from("SR"), String::from("JQ"), String::from("wH"), String::from("OR"), String::from("uv"), String::from("Tf")],
    );
}

#[test]
fn hiberella_auto_gen_test_617() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "wo.2a.LV.OG",
         "wo.2a.LV.OG.9P.CC.ja.Jd.w9",
         vec![String::from("9P"), String::from("CC"), String::from("ja"), String::from("Jd"), String::from("w9")],
    );
}

#[test]
fn hiberella_auto_gen_test_618() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "oN.aL.xk.oN.Iy",
         "oN.aL.xk.oN.Iy.J9.yZ.pP.Dk",
         vec![String::from("J9"), String::from("yZ"), String::from("pP"), String::from("Dk")],
    );
}

#[test]
fn hiberella_auto_gen_test_619() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "QH.vO.fR.hE.2H.gD",
         "QH.vO.fR.hE.2H.gD.OK.Xi.7V",
         vec![String::from("OK"), String::from("Xi"), String::from("7V")],
    );
}

#[test]
fn hiberella_auto_gen_test_620() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "xL.qQ.Gt.TX.8R.ER.Dg",
         "xL.qQ.Gt.TX.8R.ER.Dg.24.pm",
         vec![String::from("24"), String::from("pm")],
    );
}

#[test]
fn hiberella_auto_gen_test_621() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "ZA.5a.rh.ZW.en.iz.VQ.W9",
         "ZA.5a.rh.ZW.en.iz.VQ.W9.RX",
         vec![String::from("RX")],
    );
}

#[test]
fn hiberella_auto_gen_test_622() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "EH",
         "EH.Dp.8K.YT.LI.6Y.xD.L3.RM.fK",
         vec![String::from("Dp"), String::from("8K"), String::from("YT"), String::from("LI"), String::from("6Y"), String::from("xD"), String::from("L3"), String::from("RM"), String::from("fK")],
    );
}

#[test]
fn hiberella_auto_gen_test_623() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "xB.B3",
         "xB.B3.Et.dU.lw.ua.aC.BZ.Rz.H9",
         vec![String::from("Et"), String::from("dU"), String::from("lw"), String::from("ua"), String::from("aC"), String::from("BZ"), String::from("Rz"), String::from("H9")],
    );
}

#[test]
fn hiberella_auto_gen_test_624() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "PD.tk.As",
         "PD.tk.As.Zp.B4.jz.Ps.cO.Ll.JF",
         vec![String::from("Zp"), String::from("B4"), String::from("jz"), String::from("Ps"), String::from("cO"), String::from("Ll"), String::from("JF")],
    );
}

#[test]
fn hiberella_auto_gen_test_625() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "YR.vM.Ao.MH",
         "YR.vM.Ao.MH.vF.GH.Ci.AH.uQ.R6",
         vec![String::from("vF"), String::from("GH"), String::from("Ci"), String::from("AH"), String::from("uQ"), String::from("R6")],
    );
}

#[test]
fn hiberella_auto_gen_test_626() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "JG.0x.La.NY.eV",
         "JG.0x.La.NY.eV.uh.qE.id.el.bA",
         vec![String::from("uh"), String::from("qE"), String::from("id"), String::from("el"), String::from("bA")],
    );
}

#[test]
fn hiberella_auto_gen_test_627() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "uJ.WL.Eg.gg.g8.Js",
         "uJ.WL.Eg.gg.g8.Js.dX.zM.EK.G8",
         vec![String::from("dX"), String::from("zM"), String::from("EK"), String::from("G8")],
    );
}

#[test]
fn hiberella_auto_gen_test_628() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "8u.QH.NC.ef.tY.Qr.fT",
         "8u.QH.NC.ef.tY.Qr.fT.Fj.4z.aE",
         vec![String::from("Fj"), String::from("4z"), String::from("aE")],
    );
}

#[test]
fn hiberella_auto_gen_test_629() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "l9.KI.pQ.eg.GF.xi.0x.W0",
         "l9.KI.pQ.eg.GF.xi.0x.W0.gL.q3",
         vec![String::from("gL"), String::from("q3")],
    );
}

#[test]
fn hiberella_auto_gen_test_630() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "LJ.qF.OQ.8x.OV.ZV.jY.k9.IE",
         "LJ.qF.OQ.8x.OV.ZV.jY.k9.IE.rU",
         vec![String::from("rU")],
    );
}

#[test]
fn hiberella_auto_gen_test_631() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "cM",
         "cM.eI.Ae.lL.iJ.DW.uw.2x.6l.nf.Nv",
         vec![String::from("eI"), String::from("Ae"), String::from("lL"), String::from("iJ"), String::from("DW"), String::from("uw"), String::from("2x"), String::from("6l"), String::from("nf"), String::from("Nv")],
    );
}

#[test]
fn hiberella_auto_gen_test_632() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "dx.fm",
         "dx.fm.6P.UK.wp.Rs.sn.56.Xx.0Y.tL",
         vec![String::from("6P"), String::from("UK"), String::from("wp"), String::from("Rs"), String::from("sn"), String::from("56"), String::from("Xx"), String::from("0Y"), String::from("tL")],
    );
}

#[test]
fn hiberella_auto_gen_test_633() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "YA.bV.l1",
         "YA.bV.l1.Vk.8h.x1.7V.Ro.CG.Zv.wW",
         vec![String::from("Vk"), String::from("8h"), String::from("x1"), String::from("7V"), String::from("Ro"), String::from("CG"), String::from("Zv"), String::from("wW")],
    );
}

#[test]
fn hiberella_auto_gen_test_634() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "I6.X2.44.3x",
         "I6.X2.44.3x.x3.xW.29.4F.4V.U4.Hg",
         vec![String::from("x3"), String::from("xW"), String::from("29"), String::from("4F"), String::from("4V"), String::from("U4"), String::from("Hg")],
    );
}

#[test]
fn hiberella_auto_gen_test_635() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "8X.Df.a3.NX.An",
         "8X.Df.a3.NX.An.pb.Fm.5R.Zw.0z.sm",
         vec![String::from("pb"), String::from("Fm"), String::from("5R"), String::from("Zw"), String::from("0z"), String::from("sm")],
    );
}

#[test]
fn hiberella_auto_gen_test_636() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Vf.er.5d.DI.uB.Ca",
         "Vf.er.5d.DI.uB.Ca.XR.2B.b5.Mn.jt",
         vec![String::from("XR"), String::from("2B"), String::from("b5"), String::from("Mn"), String::from("jt")],
    );
}

#[test]
fn hiberella_auto_gen_test_637() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Lb.xJ.rZ.A7.NS.I9.2z",
         "Lb.xJ.rZ.A7.NS.I9.2z.Be.HW.sC.Kr",
         vec![String::from("Be"), String::from("HW"), String::from("sC"), String::from("Kr")],
    );
}

#[test]
fn hiberella_auto_gen_test_638() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "cI.4O.nX.N6.cJ.eK.tX.2i",
         "cI.4O.nX.N6.cJ.eK.tX.2i.kU.LX.73",
         vec![String::from("kU"), String::from("LX"), String::from("73")],
    );
}

#[test]
fn hiberella_auto_gen_test_639() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Uy.Ky.q8.9w.jG.Ir.s7.tu.LL",
         "Uy.Ky.q8.9w.jG.Ir.s7.tu.LL.Kx.9u",
         vec![String::from("Kx"), String::from("9u")],
    );
}

#[test]
fn hiberella_auto_gen_test_640() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "pR.1D.Dn.N3.OW.7p.1L.sz.DH.iz",
         "pR.1D.Dn.N3.OW.7p.1L.sz.DH.iz.oJ",
         vec![String::from("oJ")],
    );
}

#[test]
fn hiberella_auto_gen_test_641() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "sh",
         "sh.9L.nP.m6.pb.pa.pz.kb.q4.e3.4G.uX",
         vec![String::from("9L"), String::from("nP"), String::from("m6"), String::from("pb"), String::from("pa"), String::from("pz"), String::from("kb"), String::from("q4"), String::from("e3"), String::from("4G"), String::from("uX")],
    );
}

#[test]
fn hiberella_auto_gen_test_642() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "er.2A",
         "er.2A.HO.kH.P0.VX.o7.D1.dr.xF.gQ.FE",
         vec![String::from("HO"), String::from("kH"), String::from("P0"), String::from("VX"), String::from("o7"), String::from("D1"), String::from("dr"), String::from("xF"), String::from("gQ"), String::from("FE")],
    );
}

#[test]
fn hiberella_auto_gen_test_643() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "ap.1u.kt",
         "ap.1u.kt.RX.1d.Aj.X7.TS.2K.mU.sx.IZ",
         vec![String::from("RX"), String::from("1d"), String::from("Aj"), String::from("X7"), String::from("TS"), String::from("2K"), String::from("mU"), String::from("sx"), String::from("IZ")],
    );
}

#[test]
fn hiberella_auto_gen_test_644() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "qv.L9.6t.jn",
         "qv.L9.6t.jn.6S.sk.1V.bD.ep.5X.6Q.NT",
         vec![String::from("6S"), String::from("sk"), String::from("1V"), String::from("bD"), String::from("ep"), String::from("5X"), String::from("6Q"), String::from("NT")],
    );
}

#[test]
fn hiberella_auto_gen_test_645() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Vg.cG.pJ.CC.El",
         "Vg.cG.pJ.CC.El.Je.D0.CM.ZU.5P.Kq.xc",
         vec![String::from("Je"), String::from("D0"), String::from("CM"), String::from("ZU"), String::from("5P"), String::from("Kq"), String::from("xc")],
    );
}

#[test]
fn hiberella_auto_gen_test_646() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "7J.FC.rm.3C.vV.eE",
         "7J.FC.rm.3C.vV.eE.z4.gV.Qb.a5.KM.sk",
         vec![String::from("z4"), String::from("gV"), String::from("Qb"), String::from("a5"), String::from("KM"), String::from("sk")],
    );
}

#[test]
fn hiberella_auto_gen_test_647() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "VZ.jO.y9.oK.IP.HY.iT",
         "VZ.jO.y9.oK.IP.HY.iT.ws.Gl.tv.10.jW",
         vec![String::from("ws"), String::from("Gl"), String::from("tv"), String::from("10"), String::from("jW")],
    );
}

#[test]
fn hiberella_auto_gen_test_648() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "ce.GS.hL.9t.nv.ai.lb.Ag",
         "ce.GS.hL.9t.nv.ai.lb.Ag.0H.Gm.jv.LJ",
         vec![String::from("0H"), String::from("Gm"), String::from("jv"), String::from("LJ")],
    );
}

#[test]
fn hiberella_auto_gen_test_649() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "4G.yW.OR.TN.cx.NQ.ix.eg.SG",
         "4G.yW.OR.TN.cx.NQ.ix.eg.SG.h1.1g.I6",
         vec![String::from("h1"), String::from("1g"), String::from("I6")],
    );
}

#[test]
fn hiberella_auto_gen_test_650() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "AZ.ie.7q.MD.jo.qz.27.Ps.3I.Km",
         "AZ.ie.7q.MD.jo.qz.27.Ps.3I.Km.AN.vN",
         vec![String::from("AN"), String::from("vN")],
    );
}

#[test]
fn hiberella_auto_gen_test_651() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "FY.it.0e.wc.2d.Ln.14.t1.oL.Zj.W9",
         "FY.it.0e.wc.2d.Ln.14.t1.oL.Zj.W9.qE",
         vec![String::from("qE")],
    );
}

#[test]
fn hiberella_auto_gen_test_652() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "L5",
         "L5.bA.Wm.Aq.NR.UG.u1.sd.H9.Gb.YK.gy.9f",
         vec![String::from("bA"), String::from("Wm"), String::from("Aq"), String::from("NR"), String::from("UG"), String::from("u1"), String::from("sd"), String::from("H9"), String::from("Gb"), String::from("YK"), String::from("gy"), String::from("9f")],
    );
}

#[test]
fn hiberella_auto_gen_test_653() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "KH.hF",
         "KH.hF.nf.wI.nc.Fx.XV.j2.yh.rf.RI.eC.bU",
         vec![String::from("nf"), String::from("wI"), String::from("nc"), String::from("Fx"), String::from("XV"), String::from("j2"), String::from("yh"), String::from("rf"), String::from("RI"), String::from("eC"), String::from("bU")],
    );
}

#[test]
fn hiberella_auto_gen_test_654() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Nf.PG.Pf",
         "Nf.PG.Pf.Vm.kk.fV.TB.wk.Bp.r9.ch.Yg.x7",
         vec![String::from("Vm"), String::from("kk"), String::from("fV"), String::from("TB"), String::from("wk"), String::from("Bp"), String::from("r9"), String::from("ch"), String::from("Yg"), String::from("x7")],
    );
}

#[test]
fn hiberella_auto_gen_test_655() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Qs.TU.5t.4e",
         "Qs.TU.5t.4e.ha.xP.2a.Fp.ma.tB.2V.1M.Cm",
         vec![String::from("ha"), String::from("xP"), String::from("2a"), String::from("Fp"), String::from("ma"), String::from("tB"), String::from("2V"), String::from("1M"), String::from("Cm")],
    );
}

#[test]
fn hiberella_auto_gen_test_656() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "ML.HS.nE.7k.ud",
         "ML.HS.nE.7k.ud.oC.z8.YW.Ti.7D.VS.yg.I2",
         vec![String::from("oC"), String::from("z8"), String::from("YW"), String::from("Ti"), String::from("7D"), String::from("VS"), String::from("yg"), String::from("I2")],
    );
}

#[test]
fn hiberella_auto_gen_test_657() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "a7.jl.sZ.JS.MJ.Md",
         "a7.jl.sZ.JS.MJ.Md.zS.cC.Rw.bz.wN.Ni.HW",
         vec![String::from("zS"), String::from("cC"), String::from("Rw"), String::from("bz"), String::from("wN"), String::from("Ni"), String::from("HW")],
    );
}

#[test]
fn hiberella_auto_gen_test_658() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Ec.DA.GK.pw.J4.3B.LH",
         "Ec.DA.GK.pw.J4.3B.LH.ar.qg.1S.Fz.pl.go",
         vec![String::from("ar"), String::from("qg"), String::from("1S"), String::from("Fz"), String::from("pl"), String::from("go")],
    );
}

#[test]
fn hiberella_auto_gen_test_659() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Mc.kb.4j.9w.Ow.Jt.ab.MX",
         "Mc.kb.4j.9w.Ow.Jt.ab.MX.z4.ra.WV.na.yy",
         vec![String::from("z4"), String::from("ra"), String::from("WV"), String::from("na"), String::from("yy")],
    );
}

#[test]
fn hiberella_auto_gen_test_660() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "sL.8p.gG.rG.3B.5Z.OB.eN.1t",
         "sL.8p.gG.rG.3B.5Z.OB.eN.1t.4D.Mh.5s.3L",
         vec![String::from("4D"), String::from("Mh"), String::from("5s"), String::from("3L")],
    );
}

#[test]
fn hiberella_auto_gen_test_661() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "4r.5T.hc.bO.sr.NA.EF.U3.bp.Ht",
         "4r.5T.hc.bO.sr.NA.EF.U3.bp.Ht.BS.jB.ul",
         vec![String::from("BS"), String::from("jB"), String::from("ul")],
    );
}

#[test]
fn hiberella_auto_gen_test_662() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "wQ.uw.rR.4i.2h.tS.4t.9E.n7.om.ty",
         "wQ.uw.rR.4i.2h.tS.4t.9E.n7.om.ty.xc.sG",
         vec![String::from("xc"), String::from("sG")],
    );
}

#[test]
fn hiberella_auto_gen_test_663() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "4x.1t.74.SC.kU.4I.Hk.w7.S7.bm.1c.OR",
         "4x.1t.74.SC.kU.4I.Hk.w7.S7.bm.1c.OR.Hs",
         vec![String::from("Hs")],
    );
}

#[test]
fn hiberella_auto_gen_test_664() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "B1",
         "B1.pZ.EX.R6.Ct.Hr.P9.So.bE.iC.j5.jd.Ar.fC",
         vec![String::from("pZ"), String::from("EX"), String::from("R6"), String::from("Ct"), String::from("Hr"), String::from("P9"), String::from("So"), String::from("bE"), String::from("iC"), String::from("j5"), String::from("jd"), String::from("Ar"), String::from("fC")],
    );
}

#[test]
fn hiberella_auto_gen_test_665() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "iy.Fp",
         "iy.Fp.2V.1o.hp.BE.iQ.pR.GI.ol.ar.9L.7t.kw",
         vec![String::from("2V"), String::from("1o"), String::from("hp"), String::from("BE"), String::from("iQ"), String::from("pR"), String::from("GI"), String::from("ol"), String::from("ar"), String::from("9L"), String::from("7t"), String::from("kw")],
    );
}

#[test]
fn hiberella_auto_gen_test_666() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Zd.Yr.UW",
         "Zd.Yr.UW.Eo.v2.IP.Cb.g1.K6.Kj.pc.vY.ki.ig",
         vec![String::from("Eo"), String::from("v2"), String::from("IP"), String::from("Cb"), String::from("g1"), String::from("K6"), String::from("Kj"), String::from("pc"), String::from("vY"), String::from("ki"), String::from("ig")],
    );
}

#[test]
fn hiberella_auto_gen_test_667() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "ax.2A.FJ.ou",
         "ax.2A.FJ.ou.2O.Xl.zc.r3.90.YI.jl.Rd.Kp.yK",
         vec![String::from("2O"), String::from("Xl"), String::from("zc"), String::from("r3"), String::from("90"), String::from("YI"), String::from("jl"), String::from("Rd"), String::from("Kp"), String::from("yK")],
    );
}

#[test]
fn hiberella_auto_gen_test_668() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "6c.J8.AK.EF.2C",
         "6c.J8.AK.EF.2C.HM.gc.ub.Ag.7f.M8.85.T6.FV",
         vec![String::from("HM"), String::from("gc"), String::from("ub"), String::from("Ag"), String::from("7f"), String::from("M8"), String::from("85"), String::from("T6"), String::from("FV")],
    );
}

#[test]
fn hiberella_auto_gen_test_669() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "qI.lh.UJ.2b.9w.a4",
         "qI.lh.UJ.2b.9w.a4.E4.sr.cj.3A.z1.Db.CF.Y4",
         vec![String::from("E4"), String::from("sr"), String::from("cj"), String::from("3A"), String::from("z1"), String::from("Db"), String::from("CF"), String::from("Y4")],
    );
}

#[test]
fn hiberella_auto_gen_test_670() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "0w.YW.0K.qC.GY.yL.VQ",
         "0w.YW.0K.qC.GY.yL.VQ.VC.YI.gU.Ee.Er.1E.GL",
         vec![String::from("VC"), String::from("YI"), String::from("gU"), String::from("Ee"), String::from("Er"), String::from("1E"), String::from("GL")],
    );
}

#[test]
fn hiberella_auto_gen_test_671() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "0J.Qu.wU.Y3.ZM.ZU.rv.77",
         "0J.Qu.wU.Y3.ZM.ZU.rv.77.jy.NT.PC.oj.Qc.3T",
         vec![String::from("jy"), String::from("NT"), String::from("PC"), String::from("oj"), String::from("Qc"), String::from("3T")],
    );
}

#[test]
fn hiberella_auto_gen_test_672() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "xT.zF.Rn.yO.3b.ee.UT.ua.Tr",
         "xT.zF.Rn.yO.3b.ee.UT.ua.Tr.JF.ze.ik.KE.Kx",
         vec![String::from("JF"), String::from("ze"), String::from("ik"), String::from("KE"), String::from("Kx")],
    );
}

#[test]
fn hiberella_auto_gen_test_673() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "TB.eZ.jL.Gr.fy.0W.iC.gB.QY.yI",
         "TB.eZ.jL.Gr.fy.0W.iC.gB.QY.yI.q3.8Q.1Q.5c",
         vec![String::from("q3"), String::from("8Q"), String::from("1Q"), String::from("5c")],
    );
}

#[test]
fn hiberella_auto_gen_test_674() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "8k.Rk.ws.ym.On.vB.qB.0u.NI.AA.Cq",
         "8k.Rk.ws.ym.On.vB.qB.0u.NI.AA.Cq.eI.1Z.YD",
         vec![String::from("eI"), String::from("1Z"), String::from("YD")],
    );
}

#[test]
fn hiberella_auto_gen_test_675() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "AM.yZ.rU.ki.mk.8y.Qg.bM.Vd.Te.C9.pI",
         "AM.yZ.rU.ki.mk.8y.Qg.bM.Vd.Te.C9.pI.cu.QG",
         vec![String::from("cu"), String::from("QG")],
    );
}

#[test]
fn hiberella_auto_gen_test_676() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "VE.IW.79.ij.Bo.LC.M8.XA.M4.Qu.qD.6k.7L",
         "VE.IW.79.ij.Bo.LC.M8.XA.M4.Qu.qD.6k.7L.Hb",
         vec![String::from("Hb")],
    );
}

#[test]
fn hiberella_auto_gen_test_677() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "3c",
         "3c.ji.VK.2K.oO.SF.j2.8M.ui.wJ.tW.os.1d.Dv.dG",
         vec![String::from("ji"), String::from("VK"), String::from("2K"), String::from("oO"), String::from("SF"), String::from("j2"), String::from("8M"), String::from("ui"), String::from("wJ"), String::from("tW"), String::from("os"), String::from("1d"), String::from("Dv"), String::from("dG")],
    );
}

#[test]
fn hiberella_auto_gen_test_678() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "LK.WV",
         "LK.WV.Ul.MA.YB.IL.MZ.cW.jq.q8.UL.H1.C2.Xg.TW",
         vec![String::from("Ul"), String::from("MA"), String::from("YB"), String::from("IL"), String::from("MZ"), String::from("cW"), String::from("jq"), String::from("q8"), String::from("UL"), String::from("H1"), String::from("C2"), String::from("Xg"), String::from("TW")],
    );
}

#[test]
fn hiberella_auto_gen_test_679() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "0P.XT.rX",
         "0P.XT.rX.u1.Kl.mP.uT.MB.g2.GE.W4.c9.GN.P1.km",
         vec![String::from("u1"), String::from("Kl"), String::from("mP"), String::from("uT"), String::from("MB"), String::from("g2"), String::from("GE"), String::from("W4"), String::from("c9"), String::from("GN"), String::from("P1"), String::from("km")],
    );
}

#[test]
fn hiberella_auto_gen_test_680() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "qo.LZ.Y6.rs",
         "qo.LZ.Y6.rs.m9.7F.KW.bb.Lg.JS.d0.mZ.U7.2v.m5",
         vec![String::from("m9"), String::from("7F"), String::from("KW"), String::from("bb"), String::from("Lg"), String::from("JS"), String::from("d0"), String::from("mZ"), String::from("U7"), String::from("2v"), String::from("m5")],
    );
}

#[test]
fn hiberella_auto_gen_test_681() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "mz.aQ.JJ.th.Rm",
         "mz.aQ.JJ.th.Rm.Y8.Mg.s9.Jb.p0.Ym.U1.7X.lH.L8",
         vec![String::from("Y8"), String::from("Mg"), String::from("s9"), String::from("Jb"), String::from("p0"), String::from("Ym"), String::from("U1"), String::from("7X"), String::from("lH"), String::from("L8")],
    );
}

#[test]
fn hiberella_auto_gen_test_682() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Yd.Vi.J2.uH.iA.2h",
         "Yd.Vi.J2.uH.iA.2h.T3.4D.ER.tY.HM.iN.5j.e0.Sq",
         vec![String::from("T3"), String::from("4D"), String::from("ER"), String::from("tY"), String::from("HM"), String::from("iN"), String::from("5j"), String::from("e0"), String::from("Sq")],
    );
}

#[test]
fn hiberella_auto_gen_test_683() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "v4.iw.fv.2V.EP.FM.8L",
         "v4.iw.fv.2V.EP.FM.8L.Zn.Hf.MF.8B.Zs.VR.LD.r0",
         vec![String::from("Zn"), String::from("Hf"), String::from("MF"), String::from("8B"), String::from("Zs"), String::from("VR"), String::from("LD"), String::from("r0")],
    );
}

#[test]
fn hiberella_auto_gen_test_684() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "TJ.2D.Su.AO.8L.hg.gl.Uu",
         "TJ.2D.Su.AO.8L.hg.gl.Uu.ZL.xA.sV.YV.i5.2g.xf",
         vec![String::from("ZL"), String::from("xA"), String::from("sV"), String::from("YV"), String::from("i5"), String::from("2g"), String::from("xf")],
    );
}

#[test]
fn hiberella_auto_gen_test_685() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "rV.xE.oJ.yw.Ov.js.jo.TY.bx",
         "rV.xE.oJ.yw.Ov.js.jo.TY.bx.F7.bG.a8.6h.JC.zc",
         vec![String::from("F7"), String::from("bG"), String::from("a8"), String::from("6h"), String::from("JC"), String::from("zc")],
    );
}

#[test]
fn hiberella_auto_gen_test_686() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "QP.2o.lG.oa.XR.1b.Su.Qw.gR.TP",
         "QP.2o.lG.oa.XR.1b.Su.Qw.gR.TP.py.NO.Ln.sQ.aG",
         vec![String::from("py"), String::from("NO"), String::from("Ln"), String::from("sQ"), String::from("aG")],
    );
}

#[test]
fn hiberella_auto_gen_test_687() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "qi.5K.0o.2q.qF.2G.Vy.MC.F4.lP.Iv",
         "qi.5K.0o.2q.qF.2G.Vy.MC.F4.lP.Iv.iC.O2.SQ.WP",
         vec![String::from("iC"), String::from("O2"), String::from("SQ"), String::from("WP")],
    );
}

#[test]
fn hiberella_auto_gen_test_688() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "mR.sw.ku.bK.sV.jv.RQ.5d.z4.Km.Uu.Ww",
         "mR.sw.ku.bK.sV.jv.RQ.5d.z4.Km.Uu.Ww.Fp.Cm.4o",
         vec![String::from("Fp"), String::from("Cm"), String::from("4o")],
    );
}

#[test]
fn hiberella_auto_gen_test_689() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "y4.Dz.bW.fp.KG.Oq.Zd.rr.Xs.l0.e6.2u.DL",
         "y4.Dz.bW.fp.KG.Oq.Zd.rr.Xs.l0.e6.2u.DL.xF.F1",
         vec![String::from("xF"), String::from("F1")],
    );
}

#[test]
fn hiberella_auto_gen_test_690() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Qp.Yx.KC.RW.02.vt.R9.7J.Ip.ZS.id.L5.nr.PR",
         "Qp.Yx.KC.RW.02.vt.R9.7J.Ip.ZS.id.L5.nr.PR.aD",
         vec![String::from("aD")],
    );
}

#[test]
fn hiberella_auto_gen_test_691() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Dw",
         "Dw.pH",
         vec![String::from("pH")],
    );
}

#[test]
fn hiberella_auto_gen_test_692() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "KB",
         "KB.uI.8V",
         vec![String::from("uI"), String::from("8V")],
    );
}

#[test]
fn hiberella_auto_gen_test_693() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Kx.1B",
         "Kx.1B.UI",
         vec![String::from("UI")],
    );
}

#[test]
fn hiberella_auto_gen_test_694() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "fj",
         "fj.Dh.Hz.4x",
         vec![String::from("Dh"), String::from("Hz"), String::from("4x")],
    );
}

#[test]
fn hiberella_auto_gen_test_695() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "N2.eY",
         "N2.eY.jr.Pp",
         vec![String::from("jr"), String::from("Pp")],
    );
}

#[test]
fn hiberella_auto_gen_test_696() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "ZU.j3.Tl",
         "ZU.j3.Tl.vD",
         vec![String::from("vD")],
    );
}

#[test]
fn hiberella_auto_gen_test_697() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "iW",
         "iW.wY.Zb.SY.Ib",
         vec![String::from("wY"), String::from("Zb"), String::from("SY"), String::from("Ib")],
    );
}

#[test]
fn hiberella_auto_gen_test_698() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "6B.id",
         "6B.id.4j.se.hG",
         vec![String::from("4j"), String::from("se"), String::from("hG")],
    );
}

#[test]
fn hiberella_auto_gen_test_699() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "xp.Ng.dt",
         "xp.Ng.dt.XA.KP",
         vec![String::from("XA"), String::from("KP")],
    );
}

#[test]
fn hiberella_auto_gen_test_700() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "JO.co.Cr.tm",
         "JO.co.Cr.tm.kc",
         vec![String::from("kc")],
    );
}

#[test]
fn hiberella_auto_gen_test_701() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "pv",
         "pv.Kj.k6.Uz.Oy.Wn",
         vec![String::from("Kj"), String::from("k6"), String::from("Uz"), String::from("Oy"), String::from("Wn")],
    );
}

#[test]
fn hiberella_auto_gen_test_702() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "lu.4M",
         "lu.4M.o5.1a.Z2.rM",
         vec![String::from("o5"), String::from("1a"), String::from("Z2"), String::from("rM")],
    );
}

#[test]
fn hiberella_auto_gen_test_703() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "XX.OT.09",
         "XX.OT.09.PF.Q4.cx",
         vec![String::from("PF"), String::from("Q4"), String::from("cx")],
    );
}

#[test]
fn hiberella_auto_gen_test_704() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "4r.4N.yD.3T",
         "4r.4N.yD.3T.rD.a6",
         vec![String::from("rD"), String::from("a6")],
    );
}

#[test]
fn hiberella_auto_gen_test_705() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "KP.Nx.N3.qt.aA",
         "KP.Nx.N3.qt.aA.6b",
         vec![String::from("6b")],
    );
}

#[test]
fn hiberella_auto_gen_test_706() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "q0",
         "q0.Ae.Ny.Rr.hZ.bq.Ce",
         vec![String::from("Ae"), String::from("Ny"), String::from("Rr"), String::from("hZ"), String::from("bq"), String::from("Ce")],
    );
}

#[test]
fn hiberella_auto_gen_test_707() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "yw.2T",
         "yw.2T.UJ.vk.hZ.3g.iG",
         vec![String::from("UJ"), String::from("vk"), String::from("hZ"), String::from("3g"), String::from("iG")],
    );
}

#[test]
fn hiberella_auto_gen_test_708() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Kp.vK.5T",
         "Kp.vK.5T.n1.sD.Wd.zz",
         vec![String::from("n1"), String::from("sD"), String::from("Wd"), String::from("zz")],
    );
}

#[test]
fn hiberella_auto_gen_test_709() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Us.v2.68.U1",
         "Us.v2.68.U1.q7.ek.bL",
         vec![String::from("q7"), String::from("ek"), String::from("bL")],
    );
}

#[test]
fn hiberella_auto_gen_test_710() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Y7.cc.oN.GB.IU",
         "Y7.cc.oN.GB.IU.ih.ly",
         vec![String::from("ih"), String::from("ly")],
    );
}

#[test]
fn hiberella_auto_gen_test_711() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "mD.af.Xs.8v.Hr.GO",
         "mD.af.Xs.8v.Hr.GO.yV",
         vec![String::from("yV")],
    );
}

#[test]
fn hiberella_auto_gen_test_712() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "qh",
         "qh.d2.z3.iI.Gi.2f.fY.rs",
         vec![String::from("d2"), String::from("z3"), String::from("iI"), String::from("Gi"), String::from("2f"), String::from("fY"), String::from("rs")],
    );
}

#[test]
fn hiberella_auto_gen_test_713() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "NB.W3",
         "NB.W3.d6.qN.bj.AH.1O.kb",
         vec![String::from("d6"), String::from("qN"), String::from("bj"), String::from("AH"), String::from("1O"), String::from("kb")],
    );
}

#[test]
fn hiberella_auto_gen_test_714() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "kn.X9.VW",
         "kn.X9.VW.Py.1g.iM.rn.al",
         vec![String::from("Py"), String::from("1g"), String::from("iM"), String::from("rn"), String::from("al")],
    );
}

#[test]
fn hiberella_auto_gen_test_715() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "8g.Ko.KK.JV",
         "8g.Ko.KK.JV.Ra.YQ.6D.Z9",
         vec![String::from("Ra"), String::from("YQ"), String::from("6D"), String::from("Z9")],
    );
}

#[test]
fn hiberella_auto_gen_test_716() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "PC.K0.nD.Sd.Fo",
         "PC.K0.nD.Sd.Fo.oc.64.8F",
         vec![String::from("oc"), String::from("64"), String::from("8F")],
    );
}

#[test]
fn hiberella_auto_gen_test_717() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Fe.Mj.Ya.7d.ux.Mp",
         "Fe.Mj.Ya.7d.ux.Mp.PO.7y",
         vec![String::from("PO"), String::from("7y")],
    );
}

#[test]
fn hiberella_auto_gen_test_718() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Ke.Nt.Nt.kj.5x.nQ.ty",
         "Ke.Nt.Nt.kj.5x.nQ.ty.e5",
         vec![String::from("e5")],
    );
}

#[test]
fn hiberella_auto_gen_test_719() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "qg",
         "qg.fs.Av.0a.8I.4l.RT.7d.gT",
         vec![String::from("fs"), String::from("Av"), String::from("0a"), String::from("8I"), String::from("4l"), String::from("RT"), String::from("7d"), String::from("gT")],
    );
}

#[test]
fn hiberella_auto_gen_test_720() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Mg.ob",
         "Mg.ob.aj.LN.xT.fi.SQ.8u.KU",
         vec![String::from("aj"), String::from("LN"), String::from("xT"), String::from("fi"), String::from("SQ"), String::from("8u"), String::from("KU")],
    );
}

#[test]
fn hiberella_auto_gen_test_721() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "2x.YE.j4",
         "2x.YE.j4.n7.Wz.Id.pZ.DC.ql",
         vec![String::from("n7"), String::from("Wz"), String::from("Id"), String::from("pZ"), String::from("DC"), String::from("ql")],
    );
}

#[test]
fn hiberella_auto_gen_test_722() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "UP.RW.0G.Gy",
         "UP.RW.0G.Gy.LW.ZA.dP.fw.iT",
         vec![String::from("LW"), String::from("ZA"), String::from("dP"), String::from("fw"), String::from("iT")],
    );
}

#[test]
fn hiberella_auto_gen_test_723() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "gZ.8u.XL.GY.Rr",
         "gZ.8u.XL.GY.Rr.Z2.aH.2h.gB",
         vec![String::from("Z2"), String::from("aH"), String::from("2h"), String::from("gB")],
    );
}

#[test]
fn hiberella_auto_gen_test_724() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "bq.u0.WH.XO.us.H1",
         "bq.u0.WH.XO.us.H1.FB.Zw.A8",
         vec![String::from("FB"), String::from("Zw"), String::from("A8")],
    );
}

#[test]
fn hiberella_auto_gen_test_725() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "dA.WH.D9.NJ.rZ.7L.S2",
         "dA.WH.D9.NJ.rZ.7L.S2.Wr.pu",
         vec![String::from("Wr"), String::from("pu")],
    );
}

#[test]
fn hiberella_auto_gen_test_726() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "8w.Xh.I9.Vx.V7.Aa.48.ho",
         "8w.Xh.I9.Vx.V7.Aa.48.ho.xn",
         vec![String::from("xn")],
    );
}

#[test]
fn hiberella_auto_gen_test_727() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "yR",
         "yR.Sm.pR.Mw.BU.Yv.Gy.vv.vV.pH",
         vec![String::from("Sm"), String::from("pR"), String::from("Mw"), String::from("BU"), String::from("Yv"), String::from("Gy"), String::from("vv"), String::from("vV"), String::from("pH")],
    );
}

#[test]
fn hiberella_auto_gen_test_728() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "0r.3p",
         "0r.3p.hC.j1.Qb.4g.rn.ZM.3c.79",
         vec![String::from("hC"), String::from("j1"), String::from("Qb"), String::from("4g"), String::from("rn"), String::from("ZM"), String::from("3c"), String::from("79")],
    );
}

#[test]
fn hiberella_auto_gen_test_729() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "vW.7G.If",
         "vW.7G.If.Dk.3Y.Ih.jF.PP.AH.yp",
         vec![String::from("Dk"), String::from("3Y"), String::from("Ih"), String::from("jF"), String::from("PP"), String::from("AH"), String::from("yp")],
    );
}

#[test]
fn hiberella_auto_gen_test_730() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "U8.FC.o0.D7",
         "U8.FC.o0.D7.K1.SN.dk.lb.MZ.3W",
         vec![String::from("K1"), String::from("SN"), String::from("dk"), String::from("lb"), String::from("MZ"), String::from("3W")],
    );
}

#[test]
fn hiberella_auto_gen_test_731() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Tt.bp.MZ.8Q.4S",
         "Tt.bp.MZ.8Q.4S.0J.hk.pY.sl.S2",
         vec![String::from("0J"), String::from("hk"), String::from("pY"), String::from("sl"), String::from("S2")],
    );
}

#[test]
fn hiberella_auto_gen_test_732() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Js.Id.7e.vu.4s.u3",
         "Js.Id.7e.vu.4s.u3.z9.2G.11.mu",
         vec![String::from("z9"), String::from("2G"), String::from("11"), String::from("mu")],
    );
}

#[test]
fn hiberella_auto_gen_test_733() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "BP.Nz.VZ.jL.jJ.Wv.EE",
         "BP.Nz.VZ.jL.jJ.Wv.EE.kL.ci.Rk",
         vec![String::from("kL"), String::from("ci"), String::from("Rk")],
    );
}

#[test]
fn hiberella_auto_gen_test_734() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Dd.TA.5r.G9.Ti.SQ.gx.j7",
         "Dd.TA.5r.G9.Ti.SQ.gx.j7.mP.WD",
         vec![String::from("mP"), String::from("WD")],
    );
}

#[test]
fn hiberella_auto_gen_test_735() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Au.AO.I9.WQ.3p.jO.eZ.bS.ji",
         "Au.AO.I9.WQ.3p.jO.eZ.bS.ji.eW",
         vec![String::from("eW")],
    );
}

#[test]
fn hiberella_auto_gen_test_736() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "FS",
         "FS.5o.qb.Io.aR.an.l4.8M.wt.EB.rL",
         vec![String::from("5o"), String::from("qb"), String::from("Io"), String::from("aR"), String::from("an"), String::from("l4"), String::from("8M"), String::from("wt"), String::from("EB"), String::from("rL")],
    );
}

#[test]
fn hiberella_auto_gen_test_737() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "8x.So",
         "8x.So.4x.xp.ZN.Bb.de.90.py.2h.M7",
         vec![String::from("4x"), String::from("xp"), String::from("ZN"), String::from("Bb"), String::from("de"), String::from("90"), String::from("py"), String::from("2h"), String::from("M7")],
    );
}

#[test]
fn hiberella_auto_gen_test_738() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "8Y.Sr.Z5",
         "8Y.Sr.Z5.ks.yf.97.GI.b8.WJ.mg.kn",
         vec![String::from("ks"), String::from("yf"), String::from("97"), String::from("GI"), String::from("b8"), String::from("WJ"), String::from("mg"), String::from("kn")],
    );
}

#[test]
fn hiberella_auto_gen_test_739() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "kN.l7.RB.zR",
         "kN.l7.RB.zR.Ki.zk.eP.aR.61.2y.Kx",
         vec![String::from("Ki"), String::from("zk"), String::from("eP"), String::from("aR"), String::from("61"), String::from("2y"), String::from("Kx")],
    );
}

#[test]
fn hiberella_auto_gen_test_740() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "uB.Ui.z1.rN.Rr",
         "uB.Ui.z1.rN.Rr.vX.Ih.IB.9d.Gc.qB",
         vec![String::from("vX"), String::from("Ih"), String::from("IB"), String::from("9d"), String::from("Gc"), String::from("qB")],
    );
}

#[test]
fn hiberella_auto_gen_test_741() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "gz.DM.99.7i.3o.tL",
         "gz.DM.99.7i.3o.tL.bP.VR.tx.k1.j4",
         vec![String::from("bP"), String::from("VR"), String::from("tx"), String::from("k1"), String::from("j4")],
    );
}

#[test]
fn hiberella_auto_gen_test_742() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "ot.LR.vX.5i.ur.RF.Sv",
         "ot.LR.vX.5i.ur.RF.Sv.vr.8W.di.rs",
         vec![String::from("vr"), String::from("8W"), String::from("di"), String::from("rs")],
    );
}

#[test]
fn hiberella_auto_gen_test_743() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "R2.h6.Us.a5.lb.DW.EE.DI",
         "R2.h6.Us.a5.lb.DW.EE.DI.MI.uw.RM",
         vec![String::from("MI"), String::from("uw"), String::from("RM")],
    );
}

#[test]
fn hiberella_auto_gen_test_744() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "qi.Pp.p5.zB.Db.rL.fv.fG.WC",
         "qi.Pp.p5.zB.Db.rL.fv.fG.WC.mD.SO",
         vec![String::from("mD"), String::from("SO")],
    );
}

#[test]
fn hiberella_auto_gen_test_745() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "2g.T4.h7.4Q.Pz.tL.1x.XQ.zh.Rv",
         "2g.T4.h7.4Q.Pz.tL.1x.XQ.zh.Rv.Y6",
         vec![String::from("Y6")],
    );
}

#[test]
fn hiberella_auto_gen_test_746() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "OQ",
         "OQ.oj.5A.Eb.AX.dx.3y.SP.YI.xB.Gb.bv",
         vec![String::from("oj"), String::from("5A"), String::from("Eb"), String::from("AX"), String::from("dx"), String::from("3y"), String::from("SP"), String::from("YI"), String::from("xB"), String::from("Gb"), String::from("bv")],
    );
}

#[test]
fn hiberella_auto_gen_test_747() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "qU.0X",
         "qU.0X.vg.u3.1j.UP.sS.St.bW.5e.Du.dn",
         vec![String::from("vg"), String::from("u3"), String::from("1j"), String::from("UP"), String::from("sS"), String::from("St"), String::from("bW"), String::from("5e"), String::from("Du"), String::from("dn")],
    );
}

#[test]
fn hiberella_auto_gen_test_748() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "mE.dx.s0",
         "mE.dx.s0.uV.yO.X1.Yi.K6.t5.nc.LH.dp",
         vec![String::from("uV"), String::from("yO"), String::from("X1"), String::from("Yi"), String::from("K6"), String::from("t5"), String::from("nc"), String::from("LH"), String::from("dp")],
    );
}

#[test]
fn hiberella_auto_gen_test_749() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Ml.l8.Y7.Fu",
         "Ml.l8.Y7.Fu.l8.if.O8.4i.b7.mE.vD.Ax",
         vec![String::from("l8"), String::from("if"), String::from("O8"), String::from("4i"), String::from("b7"), String::from("mE"), String::from("vD"), String::from("Ax")],
    );
}

#[test]
fn hiberella_auto_gen_test_750() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "zJ.Xd.4Q.FR.Ng",
         "zJ.Xd.4Q.FR.Ng.YL.oN.vo.Yu.YF.7B.PC",
         vec![String::from("YL"), String::from("oN"), String::from("vo"), String::from("Yu"), String::from("YF"), String::from("7B"), String::from("PC")],
    );
}

#[test]
fn hiberella_auto_gen_test_751() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "dN.m1.oS.nh.uF.Ec",
         "dN.m1.oS.nh.uF.Ec.44.DS.bj.we.5r.3P",
         vec![String::from("44"), String::from("DS"), String::from("bj"), String::from("we"), String::from("5r"), String::from("3P")],
    );
}

#[test]
fn hiberella_auto_gen_test_752() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "My.6n.1q.jc.Tm.n7.M2",
         "My.6n.1q.jc.Tm.n7.M2.mE.2u.a3.SH.9s",
         vec![String::from("mE"), String::from("2u"), String::from("a3"), String::from("SH"), String::from("9s")],
    );
}

#[test]
fn hiberella_auto_gen_test_753() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "VE.i2.I7.bu.kP.Pj.Sg.D7",
         "VE.i2.I7.bu.kP.Pj.Sg.D7.iC.Mb.fc.if",
         vec![String::from("iC"), String::from("Mb"), String::from("fc"), String::from("if")],
    );
}

#[test]
fn hiberella_auto_gen_test_754() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "WB.Q0.dw.0a.ee.Ck.2J.mC.UL",
         "WB.Q0.dw.0a.ee.Ck.2J.mC.UL.Bi.qw.qv",
         vec![String::from("Bi"), String::from("qw"), String::from("qv")],
    );
}

#[test]
fn hiberella_auto_gen_test_755() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Sy.M4.U0.Ll.bY.Bu.0g.zd.2u.8v",
         "Sy.M4.U0.Ll.bY.Bu.0g.zd.2u.8v.DJ.v4",
         vec![String::from("DJ"), String::from("v4")],
    );
}

#[test]
fn hiberella_auto_gen_test_756() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "yQ.0b.3A.0F.6J.SB.E0.3S.0G.uL.zQ",
         "yQ.0b.3A.0F.6J.SB.E0.3S.0G.uL.zQ.jf",
         vec![String::from("jf")],
    );
}

#[test]
fn hiberella_auto_gen_test_757() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "fq",
         "fq.4d.gl.Vg.LB.6f.Uo.S9.sE.j7.37.sJ.RB",
         vec![String::from("4d"), String::from("gl"), String::from("Vg"), String::from("LB"), String::from("6f"), String::from("Uo"), String::from("S9"), String::from("sE"), String::from("j7"), String::from("37"), String::from("sJ"), String::from("RB")],
    );
}

#[test]
fn hiberella_auto_gen_test_758() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "UT.Qq",
         "UT.Qq.zF.Cc.nP.XT.Vp.jl.j8.Mb.2f.uq.hO",
         vec![String::from("zF"), String::from("Cc"), String::from("nP"), String::from("XT"), String::from("Vp"), String::from("jl"), String::from("j8"), String::from("Mb"), String::from("2f"), String::from("uq"), String::from("hO")],
    );
}

#[test]
fn hiberella_auto_gen_test_759() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "HG.7B.ZF",
         "HG.7B.ZF.Su.rK.TM.cy.7l.BR.ho.hx.UI.DV",
         vec![String::from("Su"), String::from("rK"), String::from("TM"), String::from("cy"), String::from("7l"), String::from("BR"), String::from("ho"), String::from("hx"), String::from("UI"), String::from("DV")],
    );
}

#[test]
fn hiberella_auto_gen_test_760() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "qb.3E.p9.2j",
         "qb.3E.p9.2j.Md.KL.Me.o6.YL.G1.L2.IZ.01",
         vec![String::from("Md"), String::from("KL"), String::from("Me"), String::from("o6"), String::from("YL"), String::from("G1"), String::from("L2"), String::from("IZ"), String::from("01")],
    );
}

#[test]
fn hiberella_auto_gen_test_761() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "o7.2v.o7.j1.Aj",
         "o7.2v.o7.j1.Aj.Sg.DZ.2T.Oo.vt.zJ.jd.4f",
         vec![String::from("Sg"), String::from("DZ"), String::from("2T"), String::from("Oo"), String::from("vt"), String::from("zJ"), String::from("jd"), String::from("4f")],
    );
}

#[test]
fn hiberella_auto_gen_test_762() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "R2.3U.1D.dC.6g.9X",
         "R2.3U.1D.dC.6g.9X.LX.Tw.6M.2M.Jv.rl.5O",
         vec![String::from("LX"), String::from("Tw"), String::from("6M"), String::from("2M"), String::from("Jv"), String::from("rl"), String::from("5O")],
    );
}

#[test]
fn hiberella_auto_gen_test_763() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "GL.8R.QT.F4.Qo.Ig.0a",
         "GL.8R.QT.F4.Qo.Ig.0a.vA.fR.l4.sT.Jz.mV",
         vec![String::from("vA"), String::from("fR"), String::from("l4"), String::from("sT"), String::from("Jz"), String::from("mV")],
    );
}

#[test]
fn hiberella_auto_gen_test_764() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "yB.Co.Jc.tp.rs.Yw.7b.E7",
         "yB.Co.Jc.tp.rs.Yw.7b.E7.Cm.yN.te.iq.H9",
         vec![String::from("Cm"), String::from("yN"), String::from("te"), String::from("iq"), String::from("H9")],
    );
}

#[test]
fn hiberella_auto_gen_test_765() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "i1.Dl.LL.8q.St.ee.Ds.ld.5V",
         "i1.Dl.LL.8q.St.ee.Ds.ld.5V.kw.Au.jS.Yl",
         vec![String::from("kw"), String::from("Au"), String::from("jS"), String::from("Yl")],
    );
}

#[test]
fn hiberella_auto_gen_test_766() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "IQ.vY.bt.J7.sw.wE.Cn.ho.qF.ZI",
         "IQ.vY.bt.J7.sw.wE.Cn.ho.qF.ZI.XP.L3.Ot",
         vec![String::from("XP"), String::from("L3"), String::from("Ot")],
    );
}

#[test]
fn hiberella_auto_gen_test_767() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "16.Cc.SJ.6n.1O.IO.Cw.of.mk.FO.Fn",
         "16.Cc.SJ.6n.1O.IO.Cw.of.mk.FO.Fn.Fp.ip",
         vec![String::from("Fp"), String::from("ip")],
    );
}

#[test]
fn hiberella_auto_gen_test_768() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Ro.1a.8f.KH.xU.P0.FH.lQ.N8.kS.M5.Jc",
         "Ro.1a.8f.KH.xU.P0.FH.lQ.N8.kS.M5.Jc.Uu",
         vec![String::from("Uu")],
    );
}

#[test]
fn hiberella_auto_gen_test_769() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Di",
         "Di.Qw.oc.ri.ZI.Tq.xe.qB.pt.mV.JQ.ma.2u.RU",
         vec![String::from("Qw"), String::from("oc"), String::from("ri"), String::from("ZI"), String::from("Tq"), String::from("xe"), String::from("qB"), String::from("pt"), String::from("mV"), String::from("JQ"), String::from("ma"), String::from("2u"), String::from("RU")],
    );
}

#[test]
fn hiberella_auto_gen_test_770() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "4X.hv",
         "4X.hv.Pq.vt.7x.YZ.Ko.Xi.p5.8b.4f.lr.9K.NQ",
         vec![String::from("Pq"), String::from("vt"), String::from("7x"), String::from("YZ"), String::from("Ko"), String::from("Xi"), String::from("p5"), String::from("8b"), String::from("4f"), String::from("lr"), String::from("9K"), String::from("NQ")],
    );
}

#[test]
fn hiberella_auto_gen_test_771() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "41.GD.zO",
         "41.GD.zO.GA.xC.fB.lv.5p.G4.Zi.ax.Xq.9b.NK",
         vec![String::from("GA"), String::from("xC"), String::from("fB"), String::from("lv"), String::from("5p"), String::from("G4"), String::from("Zi"), String::from("ax"), String::from("Xq"), String::from("9b"), String::from("NK")],
    );
}

#[test]
fn hiberella_auto_gen_test_772() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "70.f6.R2.6p",
         "70.f6.R2.6p.HV.Fi.eG.Xo.Hb.Tz.nU.5M.nk.oK",
         vec![String::from("HV"), String::from("Fi"), String::from("eG"), String::from("Xo"), String::from("Hb"), String::from("Tz"), String::from("nU"), String::from("5M"), String::from("nk"), String::from("oK")],
    );
}

#[test]
fn hiberella_auto_gen_test_773() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Wh.Ea.jO.wL.6Y",
         "Wh.Ea.jO.wL.6Y.qj.6V.b0.sL.7R.vS.wJ.Ah.vl",
         vec![String::from("qj"), String::from("6V"), String::from("b0"), String::from("sL"), String::from("7R"), String::from("vS"), String::from("wJ"), String::from("Ah"), String::from("vl")],
    );
}

#[test]
fn hiberella_auto_gen_test_774() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Pq.0x.Vs.F9.vV.2r",
         "Pq.0x.Vs.F9.vV.2r.Xa.pz.in.J7.e2.SD.g9.0x",
         vec![String::from("Xa"), String::from("pz"), String::from("in"), String::from("J7"), String::from("e2"), String::from("SD"), String::from("g9"), String::from("0x")],
    );
}

#[test]
fn hiberella_auto_gen_test_775() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "ns.Wl.WD.ic.IT.H2.Ro",
         "ns.Wl.WD.ic.IT.H2.Ro.wt.2P.E8.9n.40.7V.Dl",
         vec![String::from("wt"), String::from("2P"), String::from("E8"), String::from("9n"), String::from("40"), String::from("7V"), String::from("Dl")],
    );
}

#[test]
fn hiberella_auto_gen_test_776() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "AF.3p.Tn.5c.GC.Iz.WI.YY",
         "AF.3p.Tn.5c.GC.Iz.WI.YY.4k.jR.Mx.ms.IJ.OR",
         vec![String::from("4k"), String::from("jR"), String::from("Mx"), String::from("ms"), String::from("IJ"), String::from("OR")],
    );
}

#[test]
fn hiberella_auto_gen_test_777() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "WN.GS.v2.kh.lB.ob.E1.LE.wl",
         "WN.GS.v2.kh.lB.ob.E1.LE.wl.tF.48.Xh.WT.iU",
         vec![String::from("tF"), String::from("48"), String::from("Xh"), String::from("WT"), String::from("iU")],
    );
}

#[test]
fn hiberella_auto_gen_test_778() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Nt.67.Tz.Po.cv.1d.cp.1H.cD.pU",
         "Nt.67.Tz.Po.cv.1d.cp.1H.cD.pU.gy.1P.by.5B",
         vec![String::from("gy"), String::from("1P"), String::from("by"), String::from("5B")],
    );
}

#[test]
fn hiberella_auto_gen_test_779() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Li.Xv.LU.nC.Hh.3I.Rp.eA.dc.iw.C9",
         "Li.Xv.LU.nC.Hh.3I.Rp.eA.dc.iw.C9.P7.xR.K6",
         vec![String::from("P7"), String::from("xR"), String::from("K6")],
    );
}

#[test]
fn hiberella_auto_gen_test_780() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "M2.X3.9u.uT.9r.qt.Js.fn.JY.At.6n.jz",
         "M2.X3.9u.uT.9r.qt.Js.fn.JY.At.6n.jz.xk.BO",
         vec![String::from("xk"), String::from("BO")],
    );
}

#[test]
fn hiberella_auto_gen_test_781() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Qq.Pi.8P.Sz.Rf.If.Dt.Qg.by.uZ.Vw.mq.DI",
         "Qq.Pi.8P.Sz.Rf.If.Dt.Qg.by.uZ.Vw.mq.DI.rp",
         vec![String::from("rp")],
    );
}

#[test]
fn hiberella_auto_gen_test_782() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Id",
         "Id.QN.AT.Q0.OY.hh.l3.cr.Vo.RX.0h.qC.CJ.W4.ZR",
         vec![String::from("QN"), String::from("AT"), String::from("Q0"), String::from("OY"), String::from("hh"), String::from("l3"), String::from("cr"), String::from("Vo"), String::from("RX"), String::from("0h"), String::from("qC"), String::from("CJ"), String::from("W4"), String::from("ZR")],
    );
}

#[test]
fn hiberella_auto_gen_test_783() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "B8.D0",
         "B8.D0.9l.ue.uR.iS.e8.7k.3F.XB.Pz.sy.yk.tQ.Sb",
         vec![String::from("9l"), String::from("ue"), String::from("uR"), String::from("iS"), String::from("e8"), String::from("7k"), String::from("3F"), String::from("XB"), String::from("Pz"), String::from("sy"), String::from("yk"), String::from("tQ"), String::from("Sb")],
    );
}

#[test]
fn hiberella_auto_gen_test_784() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Rr.b9.mi",
         "Rr.b9.mi.ih.KT.v6.J9.bk.mm.l7.K0.yz.1H.sl.SH",
         vec![String::from("ih"), String::from("KT"), String::from("v6"), String::from("J9"), String::from("bk"), String::from("mm"), String::from("l7"), String::from("K0"), String::from("yz"), String::from("1H"), String::from("sl"), String::from("SH")],
    );
}

#[test]
fn hiberella_auto_gen_test_785() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "2r.on.xE.kc",
         "2r.on.xE.kc.mH.e6.8l.AV.pD.X4.rV.Xh.py.Ff.ZD",
         vec![String::from("mH"), String::from("e6"), String::from("8l"), String::from("AV"), String::from("pD"), String::from("X4"), String::from("rV"), String::from("Xh"), String::from("py"), String::from("Ff"), String::from("ZD")],
    );
}

#[test]
fn hiberella_auto_gen_test_786() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "uM.Uj.iR.vD.nv",
         "uM.Uj.iR.vD.nv.bG.aK.C2.0l.Jh.o2.7h.M6.YG.oH",
         vec![String::from("bG"), String::from("aK"), String::from("C2"), String::from("0l"), String::from("Jh"), String::from("o2"), String::from("7h"), String::from("M6"), String::from("YG"), String::from("oH")],
    );
}

#[test]
fn hiberella_auto_gen_test_787() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "jk.pe.tV.4E.ec.Lj",
         "jk.pe.tV.4E.ec.Lj.MT.94.o7.P7.ci.Ke.5V.GF.P9",
         vec![String::from("MT"), String::from("94"), String::from("o7"), String::from("P7"), String::from("ci"), String::from("Ke"), String::from("5V"), String::from("GF"), String::from("P9")],
    );
}

#[test]
fn hiberella_auto_gen_test_788() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "UR.Cn.vZ.fX.4K.8c.eG",
         "UR.Cn.vZ.fX.4K.8c.eG.Gz.Np.RQ.DW.pp.Vx.vt.GS",
         vec![String::from("Gz"), String::from("Np"), String::from("RQ"), String::from("DW"), String::from("pp"), String::from("Vx"), String::from("vt"), String::from("GS")],
    );
}

#[test]
fn hiberella_auto_gen_test_789() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Kz.sC.pm.PS.k3.SJ.5Q.8K",
         "Kz.sC.pm.PS.k3.SJ.5Q.8K.c1.DQ.KR.Ps.7O.0X.Re",
         vec![String::from("c1"), String::from("DQ"), String::from("KR"), String::from("Ps"), String::from("7O"), String::from("0X"), String::from("Re")],
    );
}

#[test]
fn hiberella_auto_gen_test_790() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "30.AP.ge.pi.la.hC.C0.6f.4r",
         "30.AP.ge.pi.la.hC.C0.6f.4r.cQ.41.tE.lm.ta.Tt",
         vec![String::from("cQ"), String::from("41"), String::from("tE"), String::from("lm"), String::from("ta"), String::from("Tt")],
    );
}

#[test]
fn hiberella_auto_gen_test_791() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "cj.UT.tc.7X.T9.az.NU.5G.uy.wb",
         "cj.UT.tc.7X.T9.az.NU.5G.uy.wb.1A.pr.tk.kl.Tf",
         vec![String::from("1A"), String::from("pr"), String::from("tk"), String::from("kl"), String::from("Tf")],
    );
}

#[test]
fn hiberella_auto_gen_test_792() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "dj.zp.3d.Nw.CO.Yi.I0.NT.UX.Lb.QN",
         "dj.zp.3d.Nw.CO.Yi.I0.NT.UX.Lb.QN.TK.Nc.qj.vm",
         vec![String::from("TK"), String::from("Nc"), String::from("qj"), String::from("vm")],
    );
}

#[test]
fn hiberella_auto_gen_test_793() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "yS.RT.wA.P2.TW.tA.TY.eq.rQ.q8.55.Ws",
         "yS.RT.wA.P2.TW.tA.TY.eq.rQ.q8.55.Ws.Ur.Y5.dY",
         vec![String::from("Ur"), String::from("Y5"), String::from("dY")],
    );
}

#[test]
fn hiberella_auto_gen_test_794() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "V7.hw.Zk.Hz.Hk.Sa.wt.k4.OW.EX.2H.2I.Qs",
         "V7.hw.Zk.Hz.Hk.Sa.wt.k4.OW.EX.2H.2I.Qs.j2.XN",
         vec![String::from("j2"), String::from("XN")],
    );
}

#[test]
fn hiberella_auto_gen_test_795() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Pi.aA.Fx.uj.ZI.zT.P7.GR.xw.QN.8n.6Y.Bh.j6",
         "Pi.aA.Fx.uj.ZI.zT.P7.GR.xw.QN.8n.6Y.Bh.j6.Rz",
         vec![String::from("Rz")],
    );
}

#[test]
fn hiberella_auto_gen_test_796() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Mg",
         "Mg.ZQ",
         vec![String::from("ZQ")],
    );
}

#[test]
fn hiberella_auto_gen_test_797() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "2W",
         "2W.HZ.wH",
         vec![String::from("HZ"), String::from("wH")],
    );
}

#[test]
fn hiberella_auto_gen_test_798() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Nm.my",
         "Nm.my.Jc",
         vec![String::from("Jc")],
    );
}

#[test]
fn hiberella_auto_gen_test_799() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "ID",
         "ID.Pp.an.sI",
         vec![String::from("Pp"), String::from("an"), String::from("sI")],
    );
}

#[test]
fn hiberella_auto_gen_test_800() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "RX.W1",
         "RX.W1.pE.JO",
         vec![String::from("pE"), String::from("JO")],
    );
}

#[test]
fn hiberella_auto_gen_test_801() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "E8.hN.fT",
         "E8.hN.fT.it",
         vec![String::from("it")],
    );
}

#[test]
fn hiberella_auto_gen_test_802() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "A0",
         "A0.DX.9e.ml.OJ",
         vec![String::from("DX"), String::from("9e"), String::from("ml"), String::from("OJ")],
    );
}

#[test]
fn hiberella_auto_gen_test_803() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Wh.7G",
         "Wh.7G.2x.A8.Wn",
         vec![String::from("2x"), String::from("A8"), String::from("Wn")],
    );
}

#[test]
fn hiberella_auto_gen_test_804() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "4A.XY.Dh",
         "4A.XY.Dh.v5.UI",
         vec![String::from("v5"), String::from("UI")],
    );
}

#[test]
fn hiberella_auto_gen_test_805() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "BJ.78.6U.vH",
         "BJ.78.6U.vH.lH",
         vec![String::from("lH")],
    );
}

#[test]
fn hiberella_auto_gen_test_806() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "vl",
         "vl.pO.w6.gw.gA.aR",
         vec![String::from("pO"), String::from("w6"), String::from("gw"), String::from("gA"), String::from("aR")],
    );
}

#[test]
fn hiberella_auto_gen_test_807() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "7P.oF",
         "7P.oF.LF.Sk.Mh.2s",
         vec![String::from("LF"), String::from("Sk"), String::from("Mh"), String::from("2s")],
    );
}

#[test]
fn hiberella_auto_gen_test_808() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "EZ.B4.M4",
         "EZ.B4.M4.OO.oY.yf",
         vec![String::from("OO"), String::from("oY"), String::from("yf")],
    );
}

#[test]
fn hiberella_auto_gen_test_809() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "ja.SX.jA.gC",
         "ja.SX.jA.gC.jt.Gd",
         vec![String::from("jt"), String::from("Gd")],
    );
}

#[test]
fn hiberella_auto_gen_test_810() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "4E.hS.Wy.Y8.B2",
         "4E.hS.Wy.Y8.B2.V9",
         vec![String::from("V9")],
    );
}

#[test]
fn hiberella_auto_gen_test_811() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "ms",
         "ms.IZ.Ak.PM.au.pi.Sq",
         vec![String::from("IZ"), String::from("Ak"), String::from("PM"), String::from("au"), String::from("pi"), String::from("Sq")],
    );
}

#[test]
fn hiberella_auto_gen_test_812() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Jq.Mo",
         "Jq.Mo.WM.FD.GZ.VU.2w",
         vec![String::from("WM"), String::from("FD"), String::from("GZ"), String::from("VU"), String::from("2w")],
    );
}

#[test]
fn hiberella_auto_gen_test_813() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "WG.RP.G3",
         "WG.RP.G3.ji.wG.Gy.aL",
         vec![String::from("ji"), String::from("wG"), String::from("Gy"), String::from("aL")],
    );
}

#[test]
fn hiberella_auto_gen_test_814() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Wi.RV.vQ.zH",
         "Wi.RV.vQ.zH.pS.xj.Zu",
         vec![String::from("pS"), String::from("xj"), String::from("Zu")],
    );
}

#[test]
fn hiberella_auto_gen_test_815() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Vv.gd.yr.A3.kU",
         "Vv.gd.yr.A3.kU.r5.mE",
         vec![String::from("r5"), String::from("mE")],
    );
}

#[test]
fn hiberella_auto_gen_test_816() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "PJ.B4.cr.lt.RV.c5",
         "PJ.B4.cr.lt.RV.c5.y2",
         vec![String::from("y2")],
    );
}

#[test]
fn hiberella_auto_gen_test_817() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "vp",
         "vp.60.tb.So.Up.6f.YT.nj",
         vec![String::from("60"), String::from("tb"), String::from("So"), String::from("Up"), String::from("6f"), String::from("YT"), String::from("nj")],
    );
}

#[test]
fn hiberella_auto_gen_test_818() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "bv.dX",
         "bv.dX.Xu.bk.Ov.A3.xB.cf",
         vec![String::from("Xu"), String::from("bk"), String::from("Ov"), String::from("A3"), String::from("xB"), String::from("cf")],
    );
}

#[test]
fn hiberella_auto_gen_test_819() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "li.1G.Bb",
         "li.1G.Bb.8H.nb.zO.No.w5",
         vec![String::from("8H"), String::from("nb"), String::from("zO"), String::from("No"), String::from("w5")],
    );
}

#[test]
fn hiberella_auto_gen_test_820() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "MT.Zb.Hs.fr",
         "MT.Zb.Hs.fr.UW.i7.ep.IO",
         vec![String::from("UW"), String::from("i7"), String::from("ep"), String::from("IO")],
    );
}

#[test]
fn hiberella_auto_gen_test_821() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "fW.l7.Sm.hq.fV",
         "fW.l7.Sm.hq.fV.aq.Pu.ep",
         vec![String::from("aq"), String::from("Pu"), String::from("ep")],
    );
}

#[test]
fn hiberella_auto_gen_test_822() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Ib.xM.JI.bg.AM.9J",
         "Ib.xM.JI.bg.AM.9J.Ay.X4",
         vec![String::from("Ay"), String::from("X4")],
    );
}

#[test]
fn hiberella_auto_gen_test_823() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "1i.Ht.RE.M4.7P.tR.O1",
         "1i.Ht.RE.M4.7P.tR.O1.KX",
         vec![String::from("KX")],
    );
}

#[test]
fn hiberella_auto_gen_test_824() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "1D",
         "1D.0F.vy.yj.vd.F5.U5.Wk.nJ",
         vec![String::from("0F"), String::from("vy"), String::from("yj"), String::from("vd"), String::from("F5"), String::from("U5"), String::from("Wk"), String::from("nJ")],
    );
}

#[test]
fn hiberella_auto_gen_test_825() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "WO.6S",
         "WO.6S.Ey.1p.fP.Mw.4C.bX.qQ",
         vec![String::from("Ey"), String::from("1p"), String::from("fP"), String::from("Mw"), String::from("4C"), String::from("bX"), String::from("qQ")],
    );
}

#[test]
fn hiberella_auto_gen_test_826() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "bt.Ea.Kv",
         "bt.Ea.Kv.qt.Bu.4A.p4.I3.BR",
         vec![String::from("qt"), String::from("Bu"), String::from("4A"), String::from("p4"), String::from("I3"), String::from("BR")],
    );
}

#[test]
fn hiberella_auto_gen_test_827() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "sN.TU.9Z.uF",
         "sN.TU.9Z.uF.T5.2x.0u.Qn.qR",
         vec![String::from("T5"), String::from("2x"), String::from("0u"), String::from("Qn"), String::from("qR")],
    );
}

#[test]
fn hiberella_auto_gen_test_828() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "4J.UM.yU.ij.mF",
         "4J.UM.yU.ij.mF.zI.4X.hU.8i",
         vec![String::from("zI"), String::from("4X"), String::from("hU"), String::from("8i")],
    );
}

#[test]
fn hiberella_auto_gen_test_829() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "N6.6H.mW.ks.LF.Ew",
         "N6.6H.mW.ks.LF.Ew.GI.XE.EB",
         vec![String::from("GI"), String::from("XE"), String::from("EB")],
    );
}

#[test]
fn hiberella_auto_gen_test_830() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Ed.8C.IJ.le.QT.Sx.Ao",
         "Ed.8C.IJ.le.QT.Sx.Ao.ry.l7",
         vec![String::from("ry"), String::from("l7")],
    );
}

#[test]
fn hiberella_auto_gen_test_831() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "pf.ij.0J.oi.5v.mI.NQ.mY",
         "pf.ij.0J.oi.5v.mI.NQ.mY.OZ",
         vec![String::from("OZ")],
    );
}

#[test]
fn hiberella_auto_gen_test_832() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Ru",
         "Ru.q2.1M.nw.Gi.5y.EI.pY.KX.Xh",
         vec![String::from("q2"), String::from("1M"), String::from("nw"), String::from("Gi"), String::from("5y"), String::from("EI"), String::from("pY"), String::from("KX"), String::from("Xh")],
    );
}

#[test]
fn hiberella_auto_gen_test_833() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "FF.y1",
         "FF.y1.nw.by.Ry.sI.Xq.aF.Km.KN",
         vec![String::from("nw"), String::from("by"), String::from("Ry"), String::from("sI"), String::from("Xq"), String::from("aF"), String::from("Km"), String::from("KN")],
    );
}

#[test]
fn hiberella_auto_gen_test_834() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Zi.Xy.ja",
         "Zi.Xy.ja.ue.lJ.Fw.Yl.iJ.NI.4i",
         vec![String::from("ue"), String::from("lJ"), String::from("Fw"), String::from("Yl"), String::from("iJ"), String::from("NI"), String::from("4i")],
    );
}

#[test]
fn hiberella_auto_gen_test_835() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "hP.1s.WQ.1s",
         "hP.1s.WQ.1s.UR.yJ.Zv.He.GR.fV",
         vec![String::from("UR"), String::from("yJ"), String::from("Zv"), String::from("He"), String::from("GR"), String::from("fV")],
    );
}

#[test]
fn hiberella_auto_gen_test_836() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Tp.YP.KH.90.rH",
         "Tp.YP.KH.90.rH.Qd.CF.80.SI.Fx",
         vec![String::from("Qd"), String::from("CF"), String::from("80"), String::from("SI"), String::from("Fx")],
    );
}

#[test]
fn hiberella_auto_gen_test_837() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "5i.V4.0N.ON.hz.jm",
         "5i.V4.0N.ON.hz.jm.zO.Bl.4M.4V",
         vec![String::from("zO"), String::from("Bl"), String::from("4M"), String::from("4V")],
    );
}

#[test]
fn hiberella_auto_gen_test_838() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "gk.tf.Hd.1h.pz.1M.XL",
         "gk.tf.Hd.1h.pz.1M.XL.FF.cK.Es",
         vec![String::from("FF"), String::from("cK"), String::from("Es")],
    );
}

#[test]
fn hiberella_auto_gen_test_839() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Ji.NL.gV.oy.Rv.Xx.LF.nv",
         "Ji.NL.gV.oy.Rv.Xx.LF.nv.9I.H8",
         vec![String::from("9I"), String::from("H8")],
    );
}

#[test]
fn hiberella_auto_gen_test_840() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "vj.gN.m6.AV.VG.9p.q9.kD.Nm",
         "vj.gN.m6.AV.VG.9p.q9.kD.Nm.1o",
         vec![String::from("1o")],
    );
}

#[test]
fn hiberella_auto_gen_test_841() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "hc",
         "hc.Li.ly.pA.rg.c6.UW.kq.WQ.vV.cW",
         vec![String::from("Li"), String::from("ly"), String::from("pA"), String::from("rg"), String::from("c6"), String::from("UW"), String::from("kq"), String::from("WQ"), String::from("vV"), String::from("cW")],
    );
}

#[test]
fn hiberella_auto_gen_test_842() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "OH.lA",
         "OH.lA.nh.zT.06.o2.xU.g0.B5.q3.rw",
         vec![String::from("nh"), String::from("zT"), String::from("06"), String::from("o2"), String::from("xU"), String::from("g0"), String::from("B5"), String::from("q3"), String::from("rw")],
    );
}

#[test]
fn hiberella_auto_gen_test_843() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "DJ.OU.yU",
         "DJ.OU.yU.hX.A0.VP.xp.Fi.VJ.PF.ZF",
         vec![String::from("hX"), String::from("A0"), String::from("VP"), String::from("xp"), String::from("Fi"), String::from("VJ"), String::from("PF"), String::from("ZF")],
    );
}

#[test]
fn hiberella_auto_gen_test_844() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "wf.AD.Xb.dr",
         "wf.AD.Xb.dr.3I.eh.Uv.TT.tD.vf.63",
         vec![String::from("3I"), String::from("eh"), String::from("Uv"), String::from("TT"), String::from("tD"), String::from("vf"), String::from("63")],
    );
}

#[test]
fn hiberella_auto_gen_test_845() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "1m.Hr.Ky.hI.MP",
         "1m.Hr.Ky.hI.MP.Uj.bT.Tl.Hu.kY.AT",
         vec![String::from("Uj"), String::from("bT"), String::from("Tl"), String::from("Hu"), String::from("kY"), String::from("AT")],
    );
}

#[test]
fn hiberella_auto_gen_test_846() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "kt.Fc.6r.dC.hL.cK",
         "kt.Fc.6r.dC.hL.cK.Tn.ND.HU.6c.Kk",
         vec![String::from("Tn"), String::from("ND"), String::from("HU"), String::from("6c"), String::from("Kk")],
    );
}

#[test]
fn hiberella_auto_gen_test_847() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "2w.Xj.aL.bZ.r7.x4.Lb",
         "2w.Xj.aL.bZ.r7.x4.Lb.tR.rk.2C.g4",
         vec![String::from("tR"), String::from("rk"), String::from("2C"), String::from("g4")],
    );
}

#[test]
fn hiberella_auto_gen_test_848() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Vh.Sw.Uo.kb.L4.y9.Iq.WZ",
         "Vh.Sw.Uo.kb.L4.y9.Iq.WZ.gY.KC.yn",
         vec![String::from("gY"), String::from("KC"), String::from("yn")],
    );
}

#[test]
fn hiberella_auto_gen_test_849() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "ow.P4.gn.em.XG.yx.1e.0H.HK",
         "ow.P4.gn.em.XG.yx.1e.0H.HK.mr.6n",
         vec![String::from("mr"), String::from("6n")],
    );
}

#[test]
fn hiberella_auto_gen_test_850() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "mH.Xv.fm.MC.kW.Kq.dE.Gd.Zi.i1",
         "mH.Xv.fm.MC.kW.Kq.dE.Gd.Zi.i1.f0",
         vec![String::from("f0")],
    );
}

#[test]
fn hiberella_auto_gen_test_851() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "8Y",
         "8Y.ov.ZT.8P.iy.QW.vD.Rt.A0.5C.yN.XR",
         vec![String::from("ov"), String::from("ZT"), String::from("8P"), String::from("iy"), String::from("QW"), String::from("vD"), String::from("Rt"), String::from("A0"), String::from("5C"), String::from("yN"), String::from("XR")],
    );
}

#[test]
fn hiberella_auto_gen_test_852() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "vi.g7",
         "vi.g7.xx.V3.1r.Ga.Kg.jr.eG.cZ.iZ.j1",
         vec![String::from("xx"), String::from("V3"), String::from("1r"), String::from("Ga"), String::from("Kg"), String::from("jr"), String::from("eG"), String::from("cZ"), String::from("iZ"), String::from("j1")],
    );
}

#[test]
fn hiberella_auto_gen_test_853() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "ul.kv.Xr",
         "ul.kv.Xr.nH.A6.vH.up.yj.C9.Kp.VB.aD",
         vec![String::from("nH"), String::from("A6"), String::from("vH"), String::from("up"), String::from("yj"), String::from("C9"), String::from("Kp"), String::from("VB"), String::from("aD")],
    );
}

#[test]
fn hiberella_auto_gen_test_854() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Ma.ln.6n.HV",
         "Ma.ln.6n.HV.ge.uY.J2.bL.8K.bQ.km.84",
         vec![String::from("ge"), String::from("uY"), String::from("J2"), String::from("bL"), String::from("8K"), String::from("bQ"), String::from("km"), String::from("84")],
    );
}

#[test]
fn hiberella_auto_gen_test_855() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "fj.R2.wg.OA.9i",
         "fj.R2.wg.OA.9i.yV.q7.Vs.Zz.eM.iT.yr",
         vec![String::from("yV"), String::from("q7"), String::from("Vs"), String::from("Zz"), String::from("eM"), String::from("iT"), String::from("yr")],
    );
}

#[test]
fn hiberella_auto_gen_test_856() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "19.Ya.j7.Sq.gc.qN",
         "19.Ya.j7.Sq.gc.qN.Yp.vY.FR.Md.aU.7y",
         vec![String::from("Yp"), String::from("vY"), String::from("FR"), String::from("Md"), String::from("aU"), String::from("7y")],
    );
}

#[test]
fn hiberella_auto_gen_test_857() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "IL.3C.tu.uS.T8.7n.45",
         "IL.3C.tu.uS.T8.7n.45.kJ.TN.8h.nK.cq",
         vec![String::from("kJ"), String::from("TN"), String::from("8h"), String::from("nK"), String::from("cq")],
    );
}

#[test]
fn hiberella_auto_gen_test_858() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "VG.jC.5F.dN.tw.gw.zt.Sd",
         "VG.jC.5F.dN.tw.gw.zt.Sd.YL.9t.NJ.0c",
         vec![String::from("YL"), String::from("9t"), String::from("NJ"), String::from("0c")],
    );
}

#[test]
fn hiberella_auto_gen_test_859() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "4N.qc.k9.4P.WL.Q1.Xj.DU.0n",
         "4N.qc.k9.4P.WL.Q1.Xj.DU.0n.pt.LN.AK",
         vec![String::from("pt"), String::from("LN"), String::from("AK")],
    );
}

#[test]
fn hiberella_auto_gen_test_860() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "gj.7O.1y.7a.VP.N1.5E.Cf.Z8.qy",
         "gj.7O.1y.7a.VP.N1.5E.Cf.Z8.qy.yd.yF",
         vec![String::from("yd"), String::from("yF")],
    );
}

#[test]
fn hiberella_auto_gen_test_861() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "ub.GY.c7.Jo.NQ.wf.f6.WH.j5.Cj.dL",
         "ub.GY.c7.Jo.NQ.wf.f6.WH.j5.Cj.dL.9E",
         vec![String::from("9E")],
    );
}

#[test]
fn hiberella_auto_gen_test_862() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "8o",
         "8o.B7.L9.G9.Xw.nY.Gi.R2.nl.ZC.6Y.mj.GA",
         vec![String::from("B7"), String::from("L9"), String::from("G9"), String::from("Xw"), String::from("nY"), String::from("Gi"), String::from("R2"), String::from("nl"), String::from("ZC"), String::from("6Y"), String::from("mj"), String::from("GA")],
    );
}

#[test]
fn hiberella_auto_gen_test_863() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "vm.4l",
         "vm.4l.D8.kp.Pe.qs.gX.Tk.UF.3U.lA.6G.MU",
         vec![String::from("D8"), String::from("kp"), String::from("Pe"), String::from("qs"), String::from("gX"), String::from("Tk"), String::from("UF"), String::from("3U"), String::from("lA"), String::from("6G"), String::from("MU")],
    );
}

#[test]
fn hiberella_auto_gen_test_864() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Vp.Vl.Gs",
         "Vp.Vl.Gs.6y.gG.Sc.9k.3D.mM.kK.Dl.um.r6",
         vec![String::from("6y"), String::from("gG"), String::from("Sc"), String::from("9k"), String::from("3D"), String::from("mM"), String::from("kK"), String::from("Dl"), String::from("um"), String::from("r6")],
    );
}

#[test]
fn hiberella_auto_gen_test_865() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "fI.g8.bv.3O",
         "fI.g8.bv.3O.9N.LS.Si.JQ.my.79.cf.W8.Gu",
         vec![String::from("9N"), String::from("LS"), String::from("Si"), String::from("JQ"), String::from("my"), String::from("79"), String::from("cf"), String::from("W8"), String::from("Gu")],
    );
}

#[test]
fn hiberella_auto_gen_test_866() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "So.yQ.N8.y7.vj",
         "So.yQ.N8.y7.vj.Y5.vF.uT.1l.OB.rL.pv.8x",
         vec![String::from("Y5"), String::from("vF"), String::from("uT"), String::from("1l"), String::from("OB"), String::from("rL"), String::from("pv"), String::from("8x")],
    );
}

#[test]
fn hiberella_auto_gen_test_867() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "KG.IH.I3.MZ.Fe.sY",
         "KG.IH.I3.MZ.Fe.sY.yH.hd.zy.c1.fX.yM.10",
         vec![String::from("yH"), String::from("hd"), String::from("zy"), String::from("c1"), String::from("fX"), String::from("yM"), String::from("10")],
    );
}

#[test]
fn hiberella_auto_gen_test_868() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "y5.fU.9w.se.Wr.3g.ei",
         "y5.fU.9w.se.Wr.3g.ei.LK.eg.NS.eI.8M.kC",
         vec![String::from("LK"), String::from("eg"), String::from("NS"), String::from("eI"), String::from("8M"), String::from("kC")],
    );
}

#[test]
fn hiberella_auto_gen_test_869() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "gB.Ih.Vr.M2.Na.ny.jb.sC",
         "gB.Ih.Vr.M2.Na.ny.jb.sC.bX.8B.px.6W.bi",
         vec![String::from("bX"), String::from("8B"), String::from("px"), String::from("6W"), String::from("bi")],
    );
}

#[test]
fn hiberella_auto_gen_test_870() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "3z.7h.PV.qy.Pm.Gt.Ir.eg.1c",
         "3z.7h.PV.qy.Pm.Gt.Ir.eg.1c.IV.Nk.NR.jE",
         vec![String::from("IV"), String::from("Nk"), String::from("NR"), String::from("jE")],
    );
}

#[test]
fn hiberella_auto_gen_test_871() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "jj.LM.fq.qj.kp.QJ.Iz.0b.Yj.W6",
         "jj.LM.fq.qj.kp.QJ.Iz.0b.Yj.W6.Ku.wm.ZJ",
         vec![String::from("Ku"), String::from("wm"), String::from("ZJ")],
    );
}

#[test]
fn hiberella_auto_gen_test_872() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "76.Pd.SX.sI.6N.nH.Nh.2D.Xp.kp.tC",
         "76.Pd.SX.sI.6N.nH.Nh.2D.Xp.kp.tC.uc.Hw",
         vec![String::from("uc"), String::from("Hw")],
    );
}

#[test]
fn hiberella_auto_gen_test_873() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "MX.x4.t3.XG.dP.Tk.Pa.SF.P6.wK.X9.Vb",
         "MX.x4.t3.XG.dP.Tk.Pa.SF.P6.wK.X9.Vb.jI",
         vec![String::from("jI")],
    );
}

#[test]
fn hiberella_auto_gen_test_874() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "5M",
         "5M.N6.St.An.XG.8X.cR.m4.pZ.HY.YQ.N7.RU.dI",
         vec![String::from("N6"), String::from("St"), String::from("An"), String::from("XG"), String::from("8X"), String::from("cR"), String::from("m4"), String::from("pZ"), String::from("HY"), String::from("YQ"), String::from("N7"), String::from("RU"), String::from("dI")],
    );
}

#[test]
fn hiberella_auto_gen_test_875() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "ol.lh",
         "ol.lh.HI.Ar.Il.jh.VD.Z9.Tw.3u.Kg.Kl.F0.Zt",
         vec![String::from("HI"), String::from("Ar"), String::from("Il"), String::from("jh"), String::from("VD"), String::from("Z9"), String::from("Tw"), String::from("3u"), String::from("Kg"), String::from("Kl"), String::from("F0"), String::from("Zt")],
    );
}

#[test]
fn hiberella_auto_gen_test_876() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Ia.q3.7I",
         "Ia.q3.7I.qe.ED.Mt.GR.xs.0v.7Q.Tx.kg.w0.Na",
         vec![String::from("qe"), String::from("ED"), String::from("Mt"), String::from("GR"), String::from("xs"), String::from("0v"), String::from("7Q"), String::from("Tx"), String::from("kg"), String::from("w0"), String::from("Na")],
    );
}

#[test]
fn hiberella_auto_gen_test_877() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "c0.S2.Gu.WP",
         "c0.S2.Gu.WP.gS.9y.Kp.8Q.Zv.Y4.kV.GA.AX.tp",
         vec![String::from("gS"), String::from("9y"), String::from("Kp"), String::from("8Q"), String::from("Zv"), String::from("Y4"), String::from("kV"), String::from("GA"), String::from("AX"), String::from("tp")],
    );
}

#[test]
fn hiberella_auto_gen_test_878() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "46.I5.vZ.Q0.O5",
         "46.I5.vZ.Q0.O5.Ic.aS.eW.zL.Pj.wE.CM.Sw.5C",
         vec![String::from("Ic"), String::from("aS"), String::from("eW"), String::from("zL"), String::from("Pj"), String::from("wE"), String::from("CM"), String::from("Sw"), String::from("5C")],
    );
}

#[test]
fn hiberella_auto_gen_test_879() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "9r.VD.2V.Ul.pb.r8",
         "9r.VD.2V.Ul.pb.r8.Ca.4X.SR.Kl.r8.Kl.Al.EV",
         vec![String::from("Ca"), String::from("4X"), String::from("SR"), String::from("Kl"), String::from("r8"), String::from("Kl"), String::from("Al"), String::from("EV")],
    );
}

#[test]
fn hiberella_auto_gen_test_880() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "hp.Vy.cS.4l.Gg.51.fd",
         "hp.Vy.cS.4l.Gg.51.fd.tP.Z4.Mq.Ln.8h.Jg.ni",
         vec![String::from("tP"), String::from("Z4"), String::from("Mq"), String::from("Ln"), String::from("8h"), String::from("Jg"), String::from("ni")],
    );
}

#[test]
fn hiberella_auto_gen_test_881() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "H5.ck.sc.53.lE.sU.56.Jo",
         "H5.ck.sc.53.lE.sU.56.Jo.c1.Xj.N9.1C.po.ib",
         vec![String::from("c1"), String::from("Xj"), String::from("N9"), String::from("1C"), String::from("po"), String::from("ib")],
    );
}

#[test]
fn hiberella_auto_gen_test_882() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "ox.rb.x3.bw.sz.7a.b6.TR.3k",
         "ox.rb.x3.bw.sz.7a.b6.TR.3k.2m.xl.hX.hv.70",
         vec![String::from("2m"), String::from("xl"), String::from("hX"), String::from("hv"), String::from("70")],
    );
}

#[test]
fn hiberella_auto_gen_test_883() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "nw.ao.8q.El.0h.et.hs.u2.CZ.SP",
         "nw.ao.8q.El.0h.et.hs.u2.CZ.SP.z0.sD.yl.PC",
         vec![String::from("z0"), String::from("sD"), String::from("yl"), String::from("PC")],
    );
}

#[test]
fn hiberella_auto_gen_test_884() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "56.qs.zL.8u.pv.kj.dF.un.ja.Ae.Iy",
         "56.qs.zL.8u.pv.kj.dF.un.ja.Ae.Iy.TA.4w.OH",
         vec![String::from("TA"), String::from("4w"), String::from("OH")],
    );
}

#[test]
fn hiberella_auto_gen_test_885() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "pa.Pp.WU.WI.Tu.bC.rl.OP.vN.UE.Bq.no",
         "pa.Pp.WU.WI.Tu.bC.rl.OP.vN.UE.Bq.no.be.4a",
         vec![String::from("be"), String::from("4a")],
    );
}

#[test]
fn hiberella_auto_gen_test_886() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Hv.gG.id.Uj.Mr.ug.H7.wv.2N.C1.JK.Eo.QQ",
         "Hv.gG.id.Uj.Mr.ug.H7.wv.2N.C1.JK.Eo.QQ.U6",
         vec![String::from("U6")],
    );
}

#[test]
fn hiberella_auto_gen_test_887() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "hA",
         "hA.YQ.uf.i5.50.ip.VD.lm.YM.YS.dW.Wr.5p.la.YF",
         vec![String::from("YQ"), String::from("uf"), String::from("i5"), String::from("50"), String::from("ip"), String::from("VD"), String::from("lm"), String::from("YM"), String::from("YS"), String::from("dW"), String::from("Wr"), String::from("5p"), String::from("la"), String::from("YF")],
    );
}

#[test]
fn hiberella_auto_gen_test_888() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "gs.O0",
         "gs.O0.Tr.Df.Sj.sD.aI.rU.3B.SB.bh.eq.wr.7G.Xh",
         vec![String::from("Tr"), String::from("Df"), String::from("Sj"), String::from("sD"), String::from("aI"), String::from("rU"), String::from("3B"), String::from("SB"), String::from("bh"), String::from("eq"), String::from("wr"), String::from("7G"), String::from("Xh")],
    );
}

#[test]
fn hiberella_auto_gen_test_889() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Pz.4Z.3p",
         "Pz.4Z.3p.cg.k9.Gp.S5.EJ.r5.Oq.I3.Mp.pW.nm.q2",
         vec![String::from("cg"), String::from("k9"), String::from("Gp"), String::from("S5"), String::from("EJ"), String::from("r5"), String::from("Oq"), String::from("I3"), String::from("Mp"), String::from("pW"), String::from("nm"), String::from("q2")],
    );
}

#[test]
fn hiberella_auto_gen_test_890() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "5v.Il.Vv.wj",
         "5v.Il.Vv.wj.7F.AV.Ig.KI.7l.VI.G6.cd.3h.4V.y5",
         vec![String::from("7F"), String::from("AV"), String::from("Ig"), String::from("KI"), String::from("7l"), String::from("VI"), String::from("G6"), String::from("cd"), String::from("3h"), String::from("4V"), String::from("y5")],
    );
}

#[test]
fn hiberella_auto_gen_test_891() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "3d.Qn.X5.FA.g5",
         "3d.Qn.X5.FA.g5.Vc.BO.yU.bt.Yt.30.GW.vS.gJ.Cm",
         vec![String::from("Vc"), String::from("BO"), String::from("yU"), String::from("bt"), String::from("Yt"), String::from("30"), String::from("GW"), String::from("vS"), String::from("gJ"), String::from("Cm")],
    );
}

#[test]
fn hiberella_auto_gen_test_892() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "9J.Yp.GX.nD.IJ.N5",
         "9J.Yp.GX.nD.IJ.N5.wc.EN.uL.xe.Xo.aa.uv.7q.cS",
         vec![String::from("wc"), String::from("EN"), String::from("uL"), String::from("xe"), String::from("Xo"), String::from("aa"), String::from("uv"), String::from("7q"), String::from("cS")],
    );
}

#[test]
fn hiberella_auto_gen_test_893() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "St.aK.fa.5Q.oq.OX.gX",
         "St.aK.fa.5Q.oq.OX.gX.Tc.M9.Fb.Lz.N6.BP.LO.8G",
         vec![String::from("Tc"), String::from("M9"), String::from("Fb"), String::from("Lz"), String::from("N6"), String::from("BP"), String::from("LO"), String::from("8G")],
    );
}

#[test]
fn hiberella_auto_gen_test_894() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "B6.uF.Or.MS.b7.x7.Z8.dh",
         "B6.uF.Or.MS.b7.x7.Z8.dh.0z.7y.qY.8A.bz.fe.Pz",
         vec![String::from("0z"), String::from("7y"), String::from("qY"), String::from("8A"), String::from("bz"), String::from("fe"), String::from("Pz")],
    );
}

#[test]
fn hiberella_auto_gen_test_895() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "eB.0c.5i.4C.i3.A6.0l.At.h8",
         "eB.0c.5i.4C.i3.A6.0l.At.h8.Xx.iA.fr.nC.Yl.4Y",
         vec![String::from("Xx"), String::from("iA"), String::from("fr"), String::from("nC"), String::from("Yl"), String::from("4Y")],
    );
}

#[test]
fn hiberella_auto_gen_test_896() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "X9.yd.zo.Tf.lF.6e.T3.UG.7q.RU",
         "X9.yd.zo.Tf.lF.6e.T3.UG.7q.RU.13.Nb.IY.7J.Kq",
         vec![String::from("13"), String::from("Nb"), String::from("IY"), String::from("7J"), String::from("Kq")],
    );
}

#[test]
fn hiberella_auto_gen_test_897() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "JJ.Kx.IV.e4.yN.fN.i4.dK.Dz.jI.o6",
         "JJ.Kx.IV.e4.yN.fN.i4.dK.Dz.jI.o6.r9.N5.bT.2d",
         vec![String::from("r9"), String::from("N5"), String::from("bT"), String::from("2d")],
    );
}

#[test]
fn hiberella_auto_gen_test_898() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "Zc.dO.DB.Fs.bC.gy.Gy.Kv.m2.Kf.33.RW",
         "Zc.dO.DB.Fs.bC.gy.Gy.Kv.m2.Kf.33.RW.lR.01.p8",
         vec![String::from("lR"), String::from("01"), String::from("p8")],
    );
}

#[test]
fn hiberella_auto_gen_test_899() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "95.Gg.F6.jc.dO.b4.GK.2l.yX.jk.hj.kU.YY",
         "95.Gg.F6.jc.dO.b4.GK.2l.yX.jk.hj.kU.YY.Xy.ve",
         vec![String::from("Xy"), String::from("ve")],
    );
}

#[test]
fn hiberella_auto_gen_test_900() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
         scheme,
         "jn.fI.Wg.43.ia.Fj.I9.A1.ko.Ry.f9.Pa.vw.ry",
         "jn.fI.Wg.43.ia.Fj.I9.A1.ko.Ry.f9.Pa.vw.ry.Pv",
         vec![String::from("Pv")],
    );
}

