mod common;
pub use common::*;

use ibe_schemes::standard::hibkem1::HIBKEM1;

#[test]
fn hibkem1_auto_gen_test_1() {
   let k = 1;
   let max_levels = 1;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "7K", "7K");
}

#[test]
fn hibkem1_auto_gen_test_2() {
   let k = 1;
   let max_levels = 2;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "KQ", "KQ");
}

#[test]
fn hibkem1_auto_gen_test_3() {
   let k = 1;
   let max_levels = 2;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "cs.YL", "cs.YL");
}

#[test]
fn hibkem1_auto_gen_test_4() {
   let k = 1;
   let max_levels = 4;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "HX", "HX");
}

#[test]
fn hibkem1_auto_gen_test_5() {
   let k = 1;
   let max_levels = 4;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Wt.qE", "Wt.qE");
}

#[test]
fn hibkem1_auto_gen_test_6() {
   let k = 1;
   let max_levels = 4;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "pA.Lr.lC", "pA.Lr.lC");
}

#[test]
fn hibkem1_auto_gen_test_7() {
   let k = 1;
   let max_levels = 4;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "cJ.lg.rv.ZU", "cJ.lg.rv.ZU");
}

#[test]
fn hibkem1_auto_gen_test_8() {
   let k = 1;
   let max_levels = 8;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Lu", "Lu");
}

#[test]
fn hibkem1_auto_gen_test_9() {
   let k = 1;
   let max_levels = 8;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "og.Qs", "og.Qs");
}

#[test]
fn hibkem1_auto_gen_test_10() {
   let k = 1;
   let max_levels = 8;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "sM.b4.ez.oK", "sM.b4.ez.oK");
}

#[test]
fn hibkem1_auto_gen_test_11() {
   let k = 1;
   let max_levels = 8;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "yX.IA.OI.O2.NJ.Ac", "yX.IA.OI.O2.NJ.Ac");
}

#[test]
fn hibkem1_auto_gen_test_12() {
   let k = 1;
   let max_levels = 8;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "B9.tR.PA.uk.Q7.jS.sB", "B9.tR.PA.uk.Q7.jS.sB");
}

#[test]
fn hibkem1_auto_gen_test_13() {
   let k = 1;
   let max_levels = 8;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "di.Pi.dd.Hd.cv.JP.Vy.y3", "di.Pi.dd.Hd.cv.JP.Vy.y3");
}

#[test]
fn hibkem1_auto_gen_test_14() {
   let k = 1;
   let max_levels = 10;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "OQ", "OQ");
}

#[test]
fn hibkem1_auto_gen_test_15() {
   let k = 1;
   let max_levels = 10;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "fv.M1", "fv.M1");
}

#[test]
fn hibkem1_auto_gen_test_16() {
   let k = 1;
   let max_levels = 10;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "dF.Ga.s6.nB.CF", "dF.Ga.s6.nB.CF");
}

#[test]
fn hibkem1_auto_gen_test_17() {
   let k = 1;
   let max_levels = 10;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "9a.CD.LW.ZG.3k.Vs.rx", "9a.CD.LW.ZG.3k.Vs.rx");
}

#[test]
fn hibkem1_auto_gen_test_18() {
   let k = 1;
   let max_levels = 10;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "07.Vl.St.5z.VV.MD.Wk.Ek", "07.Vl.St.5z.VV.MD.Wk.Ek");
}

#[test]
fn hibkem1_auto_gen_test_19() {
   let k = 1;
   let max_levels = 10;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "OK.2S.U3.HJ.eG.tP.7a.0K.gM", "OK.2S.U3.HJ.eG.tP.7a.0K.gM");
}

#[test]
fn hibkem1_auto_gen_test_20() {
   let k = 1;
   let max_levels = 10;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Rj.O2.JB.8Z.FL.Pp.sA.sv.g4.fp", "Rj.O2.JB.8Z.FL.Pp.sA.sv.g4.fp");
}

#[test]
fn hibkem1_auto_gen_test_21() {
   let k = 1;
   let max_levels = 50;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Ho", "Ho");
}

#[test]
fn hibkem1_auto_gen_test_22() {
   let k = 1;
   let max_levels = 50;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "lS.q1", "lS.q1");
}

#[test]
fn hibkem1_auto_gen_test_23() {
   let k = 1;
   let max_levels = 50;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "IA.ik.SD.ah.qi.B1.SK.zF.T5.U9.Hf.yG", "IA.ik.SD.ah.qi.B1.SK.zF.T5.U9.Hf.yG");
}

#[test]
fn hibkem1_auto_gen_test_24() {
   let k = 1;
   let max_levels = 50;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "cP.Dz.uT.US.wd.Qc.wp.9D.LT.Fj.xL.Io.ye.GW.tS.ZO.Kk.mm.hx.4L.Mk.vq.si.mw.x0", "cP.Dz.uT.US.wd.Qc.wp.9D.LT.Fj.xL.Io.ye.GW.tS.ZO.Kk.mm.hx.4L.Mk.vq.si.mw.x0");
}

#[test]
fn hibkem1_auto_gen_test_25() {
   let k = 1;
   let max_levels = 50;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "05.SU.p7.j7.xk.ej.VT.tl.eU.kF.6T.vV.Jd.RK.EI.bI.O7.TJ.XW.qA.0p.GW.q5.n0.QL.Kz.mV.o3.Oz.5F.cP.uk.gy.Bn.1x.cM.Oh", "05.SU.p7.j7.xk.ej.VT.tl.eU.kF.6T.vV.Jd.RK.EI.bI.O7.TJ.XW.qA.0p.GW.q5.n0.QL.Kz.mV.o3.Oz.5F.cP.uk.gy.Bn.1x.cM.Oh");
}

#[test]
fn hibkem1_auto_gen_test_26() {
   let k = 1;
   let max_levels = 50;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "yH.hY.ab.Xq.MR.wl.az.Z3.h8.PQ.0f.g1.cO.81.NI.r3.LT.t9.r6.3p.XZ.bP.QJ.50.gy.rV.2L.02.vQ.ZK.09.Eh.db.07.S3.SI.C0.kv.U6.B3.B7.D1.zR.be.lR.WS.oq.Jv", "yH.hY.ab.Xq.MR.wl.az.Z3.h8.PQ.0f.g1.cO.81.NI.r3.LT.t9.r6.3p.XZ.bP.QJ.50.gy.rV.2L.02.vQ.ZK.09.Eh.db.07.S3.SI.C0.kv.U6.B3.B7.D1.zR.be.lR.WS.oq.Jv");
}

#[test]
fn hibkem1_auto_gen_test_27() {
   let k = 1;
   let max_levels = 50;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "xm.aR.C0.bN.X3.az.GS.ZW.Nb.pH.aK.Hu.Uv.N7.Xs.tk.sJ.MS.hf.rw.s2.gu.DM.r3.LL.m4.9i.OS.6y.Rk.KJ.VT.Kn.9Y.3Q.pk.KQ.dO.Zu.CM.Jo.Md.4N.Am.5V.bX.Uc.EV.R2", "xm.aR.C0.bN.X3.az.GS.ZW.Nb.pH.aK.Hu.Uv.N7.Xs.tk.sJ.MS.hf.rw.s2.gu.DM.r3.LL.m4.9i.OS.6y.Rk.KJ.VT.Kn.9Y.3Q.pk.KQ.dO.Zu.CM.Jo.Md.4N.Am.5V.bX.Uc.EV.R2");
}

#[test]
fn hibkem1_auto_gen_test_28() {
   let k = 1;
   let max_levels = 50;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "h0.xy.p7.5n.Mj.kk.Vj.dF.au.YN.3t.c5.lq.AS.uW.J5.yv.fv.6B.IN.Rq.NN.QF.p2.ze.7j.L3.8l.jG.0A.8e.Xh.Fn.jC.ET.Kl.QN.wH.2B.nI.3b.db.dt.QW.Bs.H7.B2.Rk.eo.P0", "h0.xy.p7.5n.Mj.kk.Vj.dF.au.YN.3t.c5.lq.AS.uW.J5.yv.fv.6B.IN.Rq.NN.QF.p2.ze.7j.L3.8l.jG.0A.8e.Xh.Fn.jC.ET.Kl.QN.wH.2B.nI.3b.db.dt.QW.Bs.H7.B2.Rk.eo.P0");
}

#[test]
fn hibkem1_auto_gen_test_29() {
   let k = 1;
   let max_levels = 100;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "iR", "iR");
}

#[test]
fn hibkem1_auto_gen_test_30() {
   let k = 1;
   let max_levels = 100;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "HP.B2", "HP.B2");
}

#[test]
fn hibkem1_auto_gen_test_31() {
   let k = 1;
   let max_levels = 100;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Qj.XC.yX.S6.F6.kT.V8.fG.oo.me.PE.sL.ys.Pe.co.db.1j.N9.X7.Nc.ge.SO.cp.eg.vw", "Qj.XC.yX.S6.F6.kT.V8.fG.oo.me.PE.sL.ys.Pe.co.db.1j.N9.X7.Nc.ge.SO.cp.eg.vw");
}

#[test]
fn hibkem1_auto_gen_test_32() {
   let k = 1;
   let max_levels = 100;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "cT.4J.ak.rr.uv.BY.oe.oA.AC.iL.hC.er.Jp.Fe.0Q.cu.Bz.Uz.yj.Lx.3l.sh.tT.BK.jA.jN.am.Ek.pL.K8.g5.dt.lV.TH.n3.v7.tS.Xy.TH.cF.bU.W4.MW.Td.Ji.jd.7h.Tc.Ni.vZ", "cT.4J.ak.rr.uv.BY.oe.oA.AC.iL.hC.er.Jp.Fe.0Q.cu.Bz.Uz.yj.Lx.3l.sh.tT.BK.jA.jN.am.Ek.pL.K8.g5.dt.lV.TH.n3.v7.tS.Xy.TH.cF.bU.W4.MW.Td.Ji.jd.7h.Tc.Ni.vZ");
}

#[test]
fn hibkem1_auto_gen_test_33() {
   let k = 1;
   let max_levels = 100;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "bn.vL.GS.dh.kU.cv.IH.Ob.kh.uY.Tl.v1.hD.44.Bq.Ts.qP.21.mx.1n.Zx.6l.Rc.W5.DY.ex.wH.9w.iV.b9.J6.hA.9v.oH.VH.cF.xL.9a.O1.oH.QK.A5.gx.bH.1W.Kl.xy.I3.On.XH.sL.ez.wM.CI.fM.dd.tY.PN.3Y.MI.fm.Uf.2M.jg.0M.hm.sg.Oy.pA.XR.ZX.xZ.4o.aZ.A0", "bn.vL.GS.dh.kU.cv.IH.Ob.kh.uY.Tl.v1.hD.44.Bq.Ts.qP.21.mx.1n.Zx.6l.Rc.W5.DY.ex.wH.9w.iV.b9.J6.hA.9v.oH.VH.cF.xL.9a.O1.oH.QK.A5.gx.bH.1W.Kl.xy.I3.On.XH.sL.ez.wM.CI.fM.dd.tY.PN.3Y.MI.fm.Uf.2M.jg.0M.hm.sg.Oy.pA.XR.ZX.xZ.4o.aZ.A0");
}

#[test]
fn hibkem1_auto_gen_test_34() {
   let k = 1;
   let max_levels = 100;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "gU.dU.rX.4a.pI.PE.dK.S5.ua.WI.at.5f.xy.0h.K6.UT.00.tI.du.7Q.ql.zD.Q1.aW.v3.xn.fM.FP.Zo.Ro.I0.KC.KA.4K.di.q2.QJ.eI.fm.dr.Vr.mm.BV.2Y.px.lS.pi.Us.nv.08.kW.cn.wr.SX.We.rR.ai.cF.Qk.R4.0z.bP.V3.EM.3Z.Zs.RV.iY.ZN.BC.oy.Te.FQ.n2.86.mm.yV.PM.8Q.1F.jw.3J.q7.ab.Qe.7w.2t.Ax.IT.H4.3b.s2.KI.RO.V2.Qs.Hh.TO", "gU.dU.rX.4a.pI.PE.dK.S5.ua.WI.at.5f.xy.0h.K6.UT.00.tI.du.7Q.ql.zD.Q1.aW.v3.xn.fM.FP.Zo.Ro.I0.KC.KA.4K.di.q2.QJ.eI.fm.dr.Vr.mm.BV.2Y.px.lS.pi.Us.nv.08.kW.cn.wr.SX.We.rR.ai.cF.Qk.R4.0z.bP.V3.EM.3Z.Zs.RV.iY.ZN.BC.oy.Te.FQ.n2.86.mm.yV.PM.8Q.1F.jw.3J.q7.ab.Qe.7w.2t.Ax.IT.H4.3b.s2.KI.RO.V2.Qs.Hh.TO");
}

#[test]
fn hibkem1_auto_gen_test_35() {
   let k = 1;
   let max_levels = 100;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "BD.QG.R7.vC.25.Yy.MG.VB.pv.KQ.Fg.6q.Nz.sE.n7.tN.1r.dP.Vv.fZ.ou.YL.lb.F8.uH.0y.76.xz.Tz.4j.Yv.fE.1A.bK.e7.za.4i.lK.PI.47.Uy.eX.4u.iI.vp.69.gp.Pv.90.Lf.PF.WO.tt.us.Pk.qr.rH.F3.Ug.QW.2l.KR.im.z8.ug.yZ.hp.4G.89.aQ.5b.e2.Da.9T.Cq.P0.Ne.SA.zr.t1.47.7H.nb.Jm.9a.7K.CE.GW.PW.YO.7i.P3.c3.SO.RX.Gc.P5.jp.L4", "BD.QG.R7.vC.25.Yy.MG.VB.pv.KQ.Fg.6q.Nz.sE.n7.tN.1r.dP.Vv.fZ.ou.YL.lb.F8.uH.0y.76.xz.Tz.4j.Yv.fE.1A.bK.e7.za.4i.lK.PI.47.Uy.eX.4u.iI.vp.69.gp.Pv.90.Lf.PF.WO.tt.us.Pk.qr.rH.F3.Ug.QW.2l.KR.im.z8.ug.yZ.hp.4G.89.aQ.5b.e2.Da.9T.Cq.P0.Ne.SA.zr.t1.47.7H.nb.Jm.9a.7K.CE.GW.PW.YO.7i.P3.c3.SO.RX.Gc.P5.jp.L4");
}

#[test]
fn hibkem1_auto_gen_test_36() {
   let k = 1;
   let max_levels = 100;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "C1.ap.8Z.FG.bj.WB.PG.Yx.d2.TI.MG.Xs.Xd.u5.0E.cV.34.X2.an.sW.uG.8b.Z1.bW.gu.UV.Kw.uK.nX.Bj.ly.Pj.LE.wt.kc.Dq.vn.OC.UH.H9.4B.yi.sz.lP.Lb.ee.kT.DA.eb.XJ.lR.iL.3M.1J.Ng.M7.we.We.Xo.Yy.Gd.Hp.Yi.7x.aH.Ds.9N.pm.c6.m6.la.VH.cg.kr.az.d3.jW.my.JU.YH.Ev.v7.NX.6g.Wr.Wv.SV.Y8.jb.w9.w3.Dn.5u.cS.18.hJ.50.cD.P4.Y0", "C1.ap.8Z.FG.bj.WB.PG.Yx.d2.TI.MG.Xs.Xd.u5.0E.cV.34.X2.an.sW.uG.8b.Z1.bW.gu.UV.Kw.uK.nX.Bj.ly.Pj.LE.wt.kc.Dq.vn.OC.UH.H9.4B.yi.sz.lP.Lb.ee.kT.DA.eb.XJ.lR.iL.3M.1J.Ng.M7.we.We.Xo.Yy.Gd.Hp.Yi.7x.aH.Ds.9N.pm.c6.m6.la.VH.cg.kr.az.d3.jW.my.JU.YH.Ev.v7.NX.6g.Wr.Wv.SV.Y8.jb.w9.w3.Dn.5u.cS.18.hJ.50.cD.P4.Y0");
}

#[test]
fn hibkem1_auto_gen_test_37() {
   let k = 1;
   let max_levels = 1;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "jV", "jV");
}

#[test]
fn hibkem1_auto_gen_test_38() {
   let k = 1;
   let max_levels = 2;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "wa", "wa");
}

#[test]
fn hibkem1_auto_gen_test_39() {
   let k = 1;
   let max_levels = 2;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "7H.dF", "7H.dF");
}

#[test]
fn hibkem1_auto_gen_test_40() {
   let k = 1;
   let max_levels = 4;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "P9", "P9");
}

#[test]
fn hibkem1_auto_gen_test_41() {
   let k = 1;
   let max_levels = 4;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "zS.4d", "zS.4d");
}

#[test]
fn hibkem1_auto_gen_test_42() {
   let k = 1;
   let max_levels = 4;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Hp.bt.BJ", "Hp.bt.BJ");
}

#[test]
fn hibkem1_auto_gen_test_43() {
   let k = 1;
   let max_levels = 4;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "zx.Qt.IB.89", "zx.Qt.IB.89");
}

#[test]
fn hibkem1_auto_gen_test_44() {
   let k = 1;
   let max_levels = 8;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "RL", "RL");
}

#[test]
fn hibkem1_auto_gen_test_45() {
   let k = 1;
   let max_levels = 8;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "cA.bj", "cA.bj");
}

#[test]
fn hibkem1_auto_gen_test_46() {
   let k = 1;
   let max_levels = 8;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "fU.Ao.jo.5g", "fU.Ao.jo.5g");
}

#[test]
fn hibkem1_auto_gen_test_47() {
   let k = 1;
   let max_levels = 8;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "aR.vz.Zw.F4.xI.fQ", "aR.vz.Zw.F4.xI.fQ");
}

#[test]
fn hibkem1_auto_gen_test_48() {
   let k = 1;
   let max_levels = 8;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "H9.ok.Dn.AA.bh.gv.7X", "H9.ok.Dn.AA.bh.gv.7X");
}

#[test]
fn hibkem1_auto_gen_test_49() {
   let k = 1;
   let max_levels = 8;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "An.4Y.4s.HV.zU.LD.Xd.k2", "An.4Y.4s.HV.zU.LD.Xd.k2");
}

#[test]
fn hibkem1_auto_gen_test_50() {
   let k = 1;
   let max_levels = 10;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "K5", "K5");
}

#[test]
fn hibkem1_auto_gen_test_51() {
   let k = 1;
   let max_levels = 10;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Xf.o4", "Xf.o4");
}

#[test]
fn hibkem1_auto_gen_test_52() {
   let k = 1;
   let max_levels = 10;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Gc.vc.kt.Uc.Fb", "Gc.vc.kt.Uc.Fb");
}

#[test]
fn hibkem1_auto_gen_test_53() {
   let k = 1;
   let max_levels = 10;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "1W.se.Oo.LN.ct.pi.MS", "1W.se.Oo.LN.ct.pi.MS");
}

#[test]
fn hibkem1_auto_gen_test_54() {
   let k = 1;
   let max_levels = 10;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "X4.rM.ik.wm.wd.d3.nh.ER", "X4.rM.ik.wm.wd.d3.nh.ER");
}

#[test]
fn hibkem1_auto_gen_test_55() {
   let k = 1;
   let max_levels = 10;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "XJ.fo.8w.7U.hm.5d.jY.Rl.l0", "XJ.fo.8w.7U.hm.5d.jY.Rl.l0");
}

#[test]
fn hibkem1_auto_gen_test_56() {
   let k = 1;
   let max_levels = 10;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Lq.oe.9g.VS.Il.dV.Zq.IA.Hv.iD", "Lq.oe.9g.VS.Il.dV.Zq.IA.Hv.iD");
}

#[test]
fn hibkem1_auto_gen_test_57() {
   let k = 1;
   let max_levels = 50;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Q5", "Q5");
}

#[test]
fn hibkem1_auto_gen_test_58() {
   let k = 1;
   let max_levels = 50;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "bg.OC", "bg.OC");
}

#[test]
fn hibkem1_auto_gen_test_59() {
   let k = 1;
   let max_levels = 50;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "ud.Si.8g.Eg.dR.CA.uY.St.nj.FN.7c.fQ", "ud.Si.8g.Eg.dR.CA.uY.St.nj.FN.7c.fQ");
}

#[test]
fn hibkem1_auto_gen_test_60() {
   let k = 1;
   let max_levels = 50;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "L2.Mx.9U.G1.Ex.nq.s2.ul.ds.Ol.gj.5L.90.K9.HB.Pc.qO.CO.Dz.0a.1x.Bo.i1.Wd.dU", "L2.Mx.9U.G1.Ex.nq.s2.ul.ds.Ol.gj.5L.90.K9.HB.Pc.qO.CO.Dz.0a.1x.Bo.i1.Wd.dU");
}

#[test]
fn hibkem1_auto_gen_test_61() {
   let k = 1;
   let max_levels = 50;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "6A.sf.Xr.x8.ht.kW.8O.yO.GI.vE.GX.FK.AY.iL.Re.ih.7N.80.2s.of.fa.au.x9.cU.ud.0Q.t3.SJ.0W.N2.V2.K1.Bb.4r.cV.im.Yn", "6A.sf.Xr.x8.ht.kW.8O.yO.GI.vE.GX.FK.AY.iL.Re.ih.7N.80.2s.of.fa.au.x9.cU.ud.0Q.t3.SJ.0W.N2.V2.K1.Bb.4r.cV.im.Yn");
}

#[test]
fn hibkem1_auto_gen_test_62() {
   let k = 1;
   let max_levels = 50;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "KG.OH.x7.7g.Bu.EU.Ou.cg.ha.vG.2m.qt.5r.cw.Cn.tu.tE.Mw.yS.i5.Ms.Up.s8.oE.bM.RF.ac.4p.Pw.lJ.E8.fw.d1.RR.Jt.6e.i1.Pm.Gg.uj.Qx.wz.AZ.vs.W6.v8.D6.P4", "KG.OH.x7.7g.Bu.EU.Ou.cg.ha.vG.2m.qt.5r.cw.Cn.tu.tE.Mw.yS.i5.Ms.Up.s8.oE.bM.RF.ac.4p.Pw.lJ.E8.fw.d1.RR.Jt.6e.i1.Pm.Gg.uj.Qx.wz.AZ.vs.W6.v8.D6.P4");
}

#[test]
fn hibkem1_auto_gen_test_63() {
   let k = 1;
   let max_levels = 50;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "IH.g9.Bp.EL.PW.OP.Dn.tv.B9.OH.Kv.7P.Ix.E9.Mb.8H.sV.PZ.Ku.zs.DQ.X0.Zv.tf.aL.Dk.l5.I7.dc.Y0.7W.5F.bo.vg.Q4.zx.Ic.aO.oZ.CU.M6.Bk.X4.YG.fM.7R.QC.TK.gd", "IH.g9.Bp.EL.PW.OP.Dn.tv.B9.OH.Kv.7P.Ix.E9.Mb.8H.sV.PZ.Ku.zs.DQ.X0.Zv.tf.aL.Dk.l5.I7.dc.Y0.7W.5F.bo.vg.Q4.zx.Ic.aO.oZ.CU.M6.Bk.X4.YG.fM.7R.QC.TK.gd");
}

#[test]
fn hibkem1_auto_gen_test_64() {
   let k = 1;
   let max_levels = 50;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "ns.KA.lS.xk.L0.2d.rL.KD.dk.9x.De.Kd.rA.ly.GB.Zv.k9.vR.5m.h2.v7.Wy.JA.8F.e4.nA.AY.z9.XO.2o.k2.ju.WD.pI.tv.le.8i.UP.LZ.lK.2Y.Qy.B0.pJ.vP.KN.Xn.Q0.yK.Lo", "ns.KA.lS.xk.L0.2d.rL.KD.dk.9x.De.Kd.rA.ly.GB.Zv.k9.vR.5m.h2.v7.Wy.JA.8F.e4.nA.AY.z9.XO.2o.k2.ju.WD.pI.tv.le.8i.UP.LZ.lK.2Y.Qy.B0.pJ.vP.KN.Xn.Q0.yK.Lo");
}

#[test]
fn hibkem1_auto_gen_test_65() {
   let k = 1;
   let max_levels = 100;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Nx", "Nx");
}

#[test]
fn hibkem1_auto_gen_test_66() {
   let k = 1;
   let max_levels = 100;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "ir.Lh", "ir.Lh");
}

#[test]
fn hibkem1_auto_gen_test_67() {
   let k = 1;
   let max_levels = 100;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "zE.8P.04.Ij.TV.VT.yc.cG.Iz.EM.9k.Zz.Pk.5z.J5.Xg.Sd.O3.88.N8.vm.83.q4.rY.Gx", "zE.8P.04.Ij.TV.VT.yc.cG.Iz.EM.9k.Zz.Pk.5z.J5.Xg.Sd.O3.88.N8.vm.83.q4.rY.Gx");
}

#[test]
fn hibkem1_auto_gen_test_68() {
   let k = 1;
   let max_levels = 100;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "e3.I8.Xz.8u.tF.SA.mJ.Oq.2S.Vo.WV.X4.eB.We.OE.wX.ab.b2.v4.sL.IU.Pk.lJ.c6.Ed.3t.Uw.aE.Av.DK.3M.ja.71.vd.kU.HY.vJ.KH.3Y.Tj.lS.UK.iF.d7.El.rt.p5.mI.KQ.3o", "e3.I8.Xz.8u.tF.SA.mJ.Oq.2S.Vo.WV.X4.eB.We.OE.wX.ab.b2.v4.sL.IU.Pk.lJ.c6.Ed.3t.Uw.aE.Av.DK.3M.ja.71.vd.kU.HY.vJ.KH.3Y.Tj.lS.UK.iF.d7.El.rt.p5.mI.KQ.3o");
}

#[test]
fn hibkem1_auto_gen_test_69() {
   let k = 1;
   let max_levels = 100;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "cz.iw.L6.NU.3i.oe.Ax.cA.kd.sB.hW.5P.Kt.05.OG.kK.qa.Vk.Qk.h3.SP.Fb.3s.o1.KW.nR.45.qr.CQ.t7.uy.Yp.Tf.AV.T4.gs.tZ.bL.WE.BC.Sm.Gj.lP.vv.9l.x5.QU.M4.Ar.ga.oF.iW.gO.UN.MZ.2B.U0.HI.BE.CN.4A.6d.9L.xh.SO.5X.9q.bd.zg.Oc.gs.o4.is.f7.iu", "cz.iw.L6.NU.3i.oe.Ax.cA.kd.sB.hW.5P.Kt.05.OG.kK.qa.Vk.Qk.h3.SP.Fb.3s.o1.KW.nR.45.qr.CQ.t7.uy.Yp.Tf.AV.T4.gs.tZ.bL.WE.BC.Sm.Gj.lP.vv.9l.x5.QU.M4.Ar.ga.oF.iW.gO.UN.MZ.2B.U0.HI.BE.CN.4A.6d.9L.xh.SO.5X.9q.bd.zg.Oc.gs.o4.is.f7.iu");
}

#[test]
fn hibkem1_auto_gen_test_70() {
   let k = 1;
   let max_levels = 100;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "4j.MJ.eE.h1.BO.PF.ZQ.Ru.Tk.nG.NK.UH.X9.Nk.RD.WW.nw.Vn.wK.dk.co.Jk.YM.Uf.o6.cK.ea.aI.4o.HP.qB.lI.iO.DP.6Q.uM.2X.lw.YI.b5.0l.DB.Y5.hO.qj.tW.CI.pT.Li.9U.68.Eh.I0.YM.ak.mi.mL.cG.90.un.YO.Qn.yi.kn.VA.WX.Er.uk.Fw.pI.bp.fZ.9d.aK.A9.fZ.6c.ck.yQ.MP.rz.3o.7e.cW.KD.Ii.5U.v7.qG.4U.ML.w8.4v.wj.XR.Ay.FA.Wb", "4j.MJ.eE.h1.BO.PF.ZQ.Ru.Tk.nG.NK.UH.X9.Nk.RD.WW.nw.Vn.wK.dk.co.Jk.YM.Uf.o6.cK.ea.aI.4o.HP.qB.lI.iO.DP.6Q.uM.2X.lw.YI.b5.0l.DB.Y5.hO.qj.tW.CI.pT.Li.9U.68.Eh.I0.YM.ak.mi.mL.cG.90.un.YO.Qn.yi.kn.VA.WX.Er.uk.Fw.pI.bp.fZ.9d.aK.A9.fZ.6c.ck.yQ.MP.rz.3o.7e.cW.KD.Ii.5U.v7.qG.4U.ML.w8.4v.wj.XR.Ay.FA.Wb");
}

#[test]
fn hibkem1_auto_gen_test_71() {
   let k = 1;
   let max_levels = 100;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "hw.Jd.mD.z0.Fz.Ii.tl.kD.v1.tw.Zl.Mh.SG.ts.IC.R8.Cp.BO.mA.TY.lQ.Lt.70.3Y.13.un.HU.sc.TR.Fz.Oq.fo.RL.oy.lt.3T.Ee.6F.1x.Ce.l2.eb.bS.Iw.vs.G9.JP.9J.aW.3Y.RI.Tv.LB.wP.Ou.ER.JD.kC.57.YS.Pn.A6.jJ.k4.uR.w8.cJ.gc.nV.BP.Q0.GJ.SJ.OT.Y5.LH.WB.mb.Z9.Eo.4q.IC.w3.HQ.GE.k5.IU.PQ.BN.gg.Sl.K6.JH.pD.E0.Co.Um.vC.pQ", "hw.Jd.mD.z0.Fz.Ii.tl.kD.v1.tw.Zl.Mh.SG.ts.IC.R8.Cp.BO.mA.TY.lQ.Lt.70.3Y.13.un.HU.sc.TR.Fz.Oq.fo.RL.oy.lt.3T.Ee.6F.1x.Ce.l2.eb.bS.Iw.vs.G9.JP.9J.aW.3Y.RI.Tv.LB.wP.Ou.ER.JD.kC.57.YS.Pn.A6.jJ.k4.uR.w8.cJ.gc.nV.BP.Q0.GJ.SJ.OT.Y5.LH.WB.mb.Z9.Eo.4q.IC.w3.HQ.GE.k5.IU.PQ.BN.gg.Sl.K6.JH.pD.E0.Co.Um.vC.pQ");
}

#[test]
fn hibkem1_auto_gen_test_72() {
   let k = 1;
   let max_levels = 100;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Jv.vU.Vp.5w.7H.AV.ig.oK.zz.8H.Et.Zk.x8.4G.2K.0x.Re.yj.ow.5R.fc.wG.to.zs.tw.E2.0G.Qg.n8.Ur.Zx.Yo.Rf.Ve.UF.nR.Vb.li.Cm.eQ.CH.wh.q1.MZ.8A.op.Bf.pu.Uu.lV.GA.gq.3X.ju.KJ.KP.cm.Fp.Pa.XL.RA.n4.J8.YO.AQ.Kl.Zh.pp.v3.Qk.gD.iI.EA.cu.MJ.D0.MX.kB.o4.4C.pr.P3.ln.Tg.ju.Tb.Up.36.3i.r1.YU.7l.xR.Sa.i4.IZ.pz.52.M3.r1", "Jv.vU.Vp.5w.7H.AV.ig.oK.zz.8H.Et.Zk.x8.4G.2K.0x.Re.yj.ow.5R.fc.wG.to.zs.tw.E2.0G.Qg.n8.Ur.Zx.Yo.Rf.Ve.UF.nR.Vb.li.Cm.eQ.CH.wh.q1.MZ.8A.op.Bf.pu.Uu.lV.GA.gq.3X.ju.KJ.KP.cm.Fp.Pa.XL.RA.n4.J8.YO.AQ.Kl.Zh.pp.v3.Qk.gD.iI.EA.cu.MJ.D0.MX.kB.o4.4C.pr.P3.ln.Tg.ju.Tb.Up.36.3i.r1.YU.7l.xR.Sa.i4.IZ.pz.52.M3.r1");
}

#[test]
fn hibkem1_auto_gen_test_73() {
   let k = 1;
   let max_levels = 1;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "CK", "CK");
}

#[test]
fn hibkem1_auto_gen_test_74() {
   let k = 1;
   let max_levels = 2;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Vg", "Vg");
}

#[test]
fn hibkem1_auto_gen_test_75() {
   let k = 1;
   let max_levels = 2;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "DN.Cu", "DN.Cu");
}

#[test]
fn hibkem1_auto_gen_test_76() {
   let k = 1;
   let max_levels = 4;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "8L", "8L");
}

#[test]
fn hibkem1_auto_gen_test_77() {
   let k = 1;
   let max_levels = 4;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "5Z.Jj", "5Z.Jj");
}

#[test]
fn hibkem1_auto_gen_test_78() {
   let k = 1;
   let max_levels = 4;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Cv.mz.q8", "Cv.mz.q8");
}

#[test]
fn hibkem1_auto_gen_test_79() {
   let k = 1;
   let max_levels = 4;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "AM.RF.yT.m1", "AM.RF.yT.m1");
}

#[test]
fn hibkem1_auto_gen_test_80() {
   let k = 1;
   let max_levels = 8;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "sG", "sG");
}

#[test]
fn hibkem1_auto_gen_test_81() {
   let k = 1;
   let max_levels = 8;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "6q.Mn", "6q.Mn");
}

#[test]
fn hibkem1_auto_gen_test_82() {
   let k = 1;
   let max_levels = 8;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Wd.d5.gL.hH", "Wd.d5.gL.hH");
}

#[test]
fn hibkem1_auto_gen_test_83() {
   let k = 1;
   let max_levels = 8;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "vY.SY.Sk.CQ.fu.zb", "vY.SY.Sk.CQ.fu.zb");
}

#[test]
fn hibkem1_auto_gen_test_84() {
   let k = 1;
   let max_levels = 8;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Ya.7f.bn.pH.ck.6J.xz", "Ya.7f.bn.pH.ck.6J.xz");
}

#[test]
fn hibkem1_auto_gen_test_85() {
   let k = 1;
   let max_levels = 8;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "9P.TS.mA.1q.Kq.MT.ft.w4", "9P.TS.mA.1q.Kq.MT.ft.w4");
}

#[test]
fn hibkem1_auto_gen_test_86() {
   let k = 1;
   let max_levels = 10;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "62", "62");
}

#[test]
fn hibkem1_auto_gen_test_87() {
   let k = 1;
   let max_levels = 10;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "bi.sl", "bi.sl");
}

#[test]
fn hibkem1_auto_gen_test_88() {
   let k = 1;
   let max_levels = 10;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "6M.dM.c1.KX.bk", "6M.dM.c1.KX.bk");
}

#[test]
fn hibkem1_auto_gen_test_89() {
   let k = 1;
   let max_levels = 10;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Qk.9A.86.hk.R7.xE.A5", "Qk.9A.86.hk.R7.xE.A5");
}

#[test]
fn hibkem1_auto_gen_test_90() {
   let k = 1;
   let max_levels = 10;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "hu.Zk.YR.Zx.lh.4J.ad.XX", "hu.Zk.YR.Zx.lh.4J.ad.XX");
}

#[test]
fn hibkem1_auto_gen_test_91() {
   let k = 1;
   let max_levels = 10;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "IQ.AJ.Af.VH.Cz.JT.tM.36.nb", "IQ.AJ.Af.VH.Cz.JT.tM.36.nb");
}

#[test]
fn hibkem1_auto_gen_test_92() {
   let k = 1;
   let max_levels = 10;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "rL.8A.h5.xn.AU.vd.Vl.El.9W.Dj", "rL.8A.h5.xn.AU.vd.Vl.El.9W.Dj");
}

#[test]
fn hibkem1_auto_gen_test_93() {
   let k = 1;
   let max_levels = 50;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "xE", "xE");
}

#[test]
fn hibkem1_auto_gen_test_94() {
   let k = 1;
   let max_levels = 50;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "bn.57", "bn.57");
}

#[test]
fn hibkem1_auto_gen_test_95() {
   let k = 1;
   let max_levels = 50;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "zV.H6.iF.gM.Q5.Q5.t7.YJ.cE.Cl.5Y.Sm", "zV.H6.iF.gM.Q5.Q5.t7.YJ.cE.Cl.5Y.Sm");
}

#[test]
fn hibkem1_auto_gen_test_96() {
   let k = 1;
   let max_levels = 50;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "8o.yu.Mu.AO.bA.zg.mq.BL.9h.47.9v.Xb.i6.uV.me.4s.PL.rU.H3.dh.18.BL.Ui.uR.Za", "8o.yu.Mu.AO.bA.zg.mq.BL.9h.47.9v.Xb.i6.uV.me.4s.PL.rU.H3.dh.18.BL.Ui.uR.Za");
}

#[test]
fn hibkem1_auto_gen_test_97() {
   let k = 1;
   let max_levels = 50;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "b6.c4.0t.XQ.y0.LX.Fj.HN.NL.M3.ID.1Y.3V.Kx.rV.dg.Nv.WF.EC.vy.2G.DO.O1.Tg.1i.Km.Rj.EC.7j.Z8.Hi.h0.We.OT.kC.3x.eX", "b6.c4.0t.XQ.y0.LX.Fj.HN.NL.M3.ID.1Y.3V.Kx.rV.dg.Nv.WF.EC.vy.2G.DO.O1.Tg.1i.Km.Rj.EC.7j.Z8.Hi.h0.We.OT.kC.3x.eX");
}

#[test]
fn hibkem1_auto_gen_test_98() {
   let k = 1;
   let max_levels = 50;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "QI.dP.75.nH.Ol.pP.c3.mi.IY.Ek.6d.IA.7D.tU.vn.8V.ae.nZ.nl.sn.Rp.A3.qg.Ou.zF.yX.W8.Ow.jh.ou.eE.Ax.P5.GY.YJ.ct.9L.Xk.l1.yH.kz.de.Zt.1N.nO.Mw.Cl.Qh", "QI.dP.75.nH.Ol.pP.c3.mi.IY.Ek.6d.IA.7D.tU.vn.8V.ae.nZ.nl.sn.Rp.A3.qg.Ou.zF.yX.W8.Ow.jh.ou.eE.Ax.P5.GY.YJ.ct.9L.Xk.l1.yH.kz.de.Zt.1N.nO.Mw.Cl.Qh");
}

#[test]
fn hibkem1_auto_gen_test_99() {
   let k = 1;
   let max_levels = 50;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "sH.5Z.hW.wq.VY.MD.QU.fq.Y7.DT.Em.AF.7N.Tl.St.6I.Rr.Fu.6u.qW.70.Tq.sj.zM.iX.yd.rh.UM.nM.bN.L8.gS.EY.E5.1M.5F.KR.lF.sV.ks.4h.IC.Br.qo.1l.5k.dQ.wb.I7", "sH.5Z.hW.wq.VY.MD.QU.fq.Y7.DT.Em.AF.7N.Tl.St.6I.Rr.Fu.6u.qW.70.Tq.sj.zM.iX.yd.rh.UM.nM.bN.L8.gS.EY.E5.1M.5F.KR.lF.sV.ks.4h.IC.Br.qo.1l.5k.dQ.wb.I7");
}

#[test]
fn hibkem1_auto_gen_test_100() {
   let k = 1;
   let max_levels = 50;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "y6.cz.SQ.LE.Kg.fM.cs.84.AY.cH.19.1E.DK.pP.AA.s2.xR.L1.Kd.Rw.tx.C9.rJ.rN.uI.vC.X8.hI.ks.8w.6K.dO.fT.Ri.HP.UC.Fv.bY.Cg.x4.PE.Z0.5t.1J.3Q.0e.bF.Ej.0C.cy", "y6.cz.SQ.LE.Kg.fM.cs.84.AY.cH.19.1E.DK.pP.AA.s2.xR.L1.Kd.Rw.tx.C9.rJ.rN.uI.vC.X8.hI.ks.8w.6K.dO.fT.Ri.HP.UC.Fv.bY.Cg.x4.PE.Z0.5t.1J.3Q.0e.bF.Ej.0C.cy");
}

#[test]
fn hibkem1_auto_gen_test_101() {
   let k = 1;
   let max_levels = 100;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "32", "32");
}

#[test]
fn hibkem1_auto_gen_test_102() {
   let k = 1;
   let max_levels = 100;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "CC.9D", "CC.9D");
}

#[test]
fn hibkem1_auto_gen_test_103() {
   let k = 1;
   let max_levels = 100;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Z2.Ne.kb.AN.Xu.n2.GL.em.Y7.O6.NT.hE.6G.Dm.Hw.vn.b9.fe.xF.T1.ar.aS.gW.z2.XQ", "Z2.Ne.kb.AN.Xu.n2.GL.em.Y7.O6.NT.hE.6G.Dm.Hw.vn.b9.fe.xF.T1.ar.aS.gW.z2.XQ");
}

#[test]
fn hibkem1_auto_gen_test_104() {
   let k = 1;
   let max_levels = 100;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "qj.ck.Lb.tu.pK.tQ.UV.Q3.8F.NK.ny.cW.hH.so.ah.KO.7k.6b.FR.HQ.Uy.mo.3Q.xN.UK.SR.Nc.1n.tX.6J.aU.rW.da.mu.Jj.gk.m6.1O.mY.2d.nA.9i.8S.BO.Jt.sA.xc.38.tq.Rp", "qj.ck.Lb.tu.pK.tQ.UV.Q3.8F.NK.ny.cW.hH.so.ah.KO.7k.6b.FR.HQ.Uy.mo.3Q.xN.UK.SR.Nc.1n.tX.6J.aU.rW.da.mu.Jj.gk.m6.1O.mY.2d.nA.9i.8S.BO.Jt.sA.xc.38.tq.Rp");
}

#[test]
fn hibkem1_auto_gen_test_105() {
   let k = 1;
   let max_levels = 100;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "QX.O0.mY.Mz.Jg.lH.lG.Lc.Aa.4o.JT.DL.6P.GM.2X.e4.c6.kk.lS.su.Nm.VG.e0.uc.im.7X.NJ.ox.MH.dS.xa.JE.Ph.JL.Ta.S0.kA.DY.z7.xL.Bc.al.z5.nq.q6.w4.MK.T7.CW.UR.9o.dl.Nt.Yt.SC.3X.VT.a8.nW.M2.b8.zu.js.Fk.vN.ZQ.G0.x1.fu.5G.zY.oA.Jl.hM.jp", "QX.O0.mY.Mz.Jg.lH.lG.Lc.Aa.4o.JT.DL.6P.GM.2X.e4.c6.kk.lS.su.Nm.VG.e0.uc.im.7X.NJ.ox.MH.dS.xa.JE.Ph.JL.Ta.S0.kA.DY.z7.xL.Bc.al.z5.nq.q6.w4.MK.T7.CW.UR.9o.dl.Nt.Yt.SC.3X.VT.a8.nW.M2.b8.zu.js.Fk.vN.ZQ.G0.x1.fu.5G.zY.oA.Jl.hM.jp");
}

#[test]
fn hibkem1_auto_gen_test_106() {
   let k = 1;
   let max_levels = 100;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "75.EV.7T.Yj.tw.7A.Os.Uj.DA.yF.yp.bw.dT.Xz.pz.GP.UN.aC.qB.kV.01.2J.RZ.Dk.kR.F9.VH.aq.km.F9.S2.L7.Os.1r.OT.7V.px.dm.ip.1Z.Ha.s3.fT.P6.Hg.9Y.Ok.AF.EW.TI.yC.Zr.1h.xa.yw.wy.Nr.2P.up.na.ez.Z3.iK.5n.b1.w7.tf.Xp.ts.JA.RZ.N6.29.R6.lP.Sk.Oy.z5.fn.bT.cs.EQ.s1.xF.eK.oJ.yz.v2.CR.4k.gj.R9.kv.xU.Eu.9v.0C.Ow", "75.EV.7T.Yj.tw.7A.Os.Uj.DA.yF.yp.bw.dT.Xz.pz.GP.UN.aC.qB.kV.01.2J.RZ.Dk.kR.F9.VH.aq.km.F9.S2.L7.Os.1r.OT.7V.px.dm.ip.1Z.Ha.s3.fT.P6.Hg.9Y.Ok.AF.EW.TI.yC.Zr.1h.xa.yw.wy.Nr.2P.up.na.ez.Z3.iK.5n.b1.w7.tf.Xp.ts.JA.RZ.N6.29.R6.lP.Sk.Oy.z5.fn.bT.cs.EQ.s1.xF.eK.oJ.yz.v2.CR.4k.gj.R9.kv.xU.Eu.9v.0C.Ow");
}

#[test]
fn hibkem1_auto_gen_test_107() {
   let k = 1;
   let max_levels = 100;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "r7.Kd.FM.pS.uk.No.9Z.l5.v2.Ey.WS.2A.XF.2q.7W.gP.op.0m.ja.5Y.bk.Qk.fY.Nt.6T.RQ.0e.wo.ow.5j.m2.a2.Hl.tZ.S4.jk.9h.Vp.1Z.8E.SR.dH.mn.UM.AT.V3.qj.Ze.ga.m1.bQ.hW.Nw.ut.bV.V6.pr.Eh.Eu.8U.NH.oB.B0.Wd.kj.oA.76.EQ.9A.Vz.RK.1d.BJ.BB.sd.Vh.8w.ig.7I.mR.US.ln.pz.rq.WB.cN.Ky.c6.PR.Cm.uZ.2U.r1.rT.eq.f1.mh.20.vB", "r7.Kd.FM.pS.uk.No.9Z.l5.v2.Ey.WS.2A.XF.2q.7W.gP.op.0m.ja.5Y.bk.Qk.fY.Nt.6T.RQ.0e.wo.ow.5j.m2.a2.Hl.tZ.S4.jk.9h.Vp.1Z.8E.SR.dH.mn.UM.AT.V3.qj.Ze.ga.m1.bQ.hW.Nw.ut.bV.V6.pr.Eh.Eu.8U.NH.oB.B0.Wd.kj.oA.76.EQ.9A.Vz.RK.1d.BJ.BB.sd.Vh.8w.ig.7I.mR.US.ln.pz.rq.WB.cN.Ky.c6.PR.Cm.uZ.2U.r1.rT.eq.f1.mh.20.vB");
}

#[test]
fn hibkem1_auto_gen_test_108() {
   let k = 1;
   let max_levels = 100;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "xg.Va.Ni.p1.of.Qh.f9.lL.HW.pf.b6.jo.AS.oK.Mm.WE.Tu.wa.UZ.lr.UT.zF.Tu.wD.zb.Pm.kk.1K.5r.Kf.vW.Aw.a6.vB.IX.aD.hS.7h.NR.M4.iM.Fr.56.pV.SZ.Fk.EF.VR.vm.Sh.bT.8Q.Pl.Li.K1.0M.du.Na.wB.XB.nf.xk.bR.n3.Ei.6J.iu.Vy.uA.01.SX.eO.Ph.kZ.Z7.So.pd.WY.Z5.LR.aU.CF.yL.u3.3f.xP.Mq.h1.rL.oJ.jq.Qt.GB.wQ.Wi.NR.2x.52.94.2F", "xg.Va.Ni.p1.of.Qh.f9.lL.HW.pf.b6.jo.AS.oK.Mm.WE.Tu.wa.UZ.lr.UT.zF.Tu.wD.zb.Pm.kk.1K.5r.Kf.vW.Aw.a6.vB.IX.aD.hS.7h.NR.M4.iM.Fr.56.pV.SZ.Fk.EF.VR.vm.Sh.bT.8Q.Pl.Li.K1.0M.du.Na.wB.XB.nf.xk.bR.n3.Ei.6J.iu.Vy.uA.01.SX.eO.Ph.kZ.Z7.So.pd.WY.Z5.LR.aU.CF.yL.u3.3f.xP.Mq.h1.rL.oJ.jq.Qt.GB.wQ.Wi.NR.2x.52.94.2F");
}

#[test]
fn hibkem1_auto_gen_test_109() {
   let k = 1;
   let max_levels = 1;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Mw", "Mw");
}

#[test]
fn hibkem1_auto_gen_test_110() {
   let k = 1;
   let max_levels = 2;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "wu", "wu");
}

#[test]
fn hibkem1_auto_gen_test_111() {
   let k = 1;
   let max_levels = 2;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Gw.Mx", "Gw.Mx");
}

#[test]
fn hibkem1_auto_gen_test_112() {
   let k = 1;
   let max_levels = 4;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "WB", "WB");
}

#[test]
fn hibkem1_auto_gen_test_113() {
   let k = 1;
   let max_levels = 4;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "79.Vh", "79.Vh");
}

#[test]
fn hibkem1_auto_gen_test_114() {
   let k = 1;
   let max_levels = 4;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "3P.Qv.LG", "3P.Qv.LG");
}

#[test]
fn hibkem1_auto_gen_test_115() {
   let k = 1;
   let max_levels = 4;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "wC.G8.1w.C3", "wC.G8.1w.C3");
}

#[test]
fn hibkem1_auto_gen_test_116() {
   let k = 1;
   let max_levels = 8;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "9R", "9R");
}

#[test]
fn hibkem1_auto_gen_test_117() {
   let k = 1;
   let max_levels = 8;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "vi.8v", "vi.8v");
}

#[test]
fn hibkem1_auto_gen_test_118() {
   let k = 1;
   let max_levels = 8;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Eo.Xw.yP.2P", "Eo.Xw.yP.2P");
}

#[test]
fn hibkem1_auto_gen_test_119() {
   let k = 1;
   let max_levels = 8;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Hy.7o.9m.ia.g8.Cd", "Hy.7o.9m.ia.g8.Cd");
}

#[test]
fn hibkem1_auto_gen_test_120() {
   let k = 1;
   let max_levels = 8;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "NP.JY.0b.fD.Lx.jz.sV", "NP.JY.0b.fD.Lx.jz.sV");
}

#[test]
fn hibkem1_auto_gen_test_121() {
   let k = 1;
   let max_levels = 8;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Kb.iE.Dq.uN.7s.QF.5F.uI", "Kb.iE.Dq.uN.7s.QF.5F.uI");
}

#[test]
fn hibkem1_auto_gen_test_122() {
   let k = 1;
   let max_levels = 10;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "d7", "d7");
}

#[test]
fn hibkem1_auto_gen_test_123() {
   let k = 1;
   let max_levels = 10;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "qV.Dx", "qV.Dx");
}

#[test]
fn hibkem1_auto_gen_test_124() {
   let k = 1;
   let max_levels = 10;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "sC.Hf.yn.KL.2F", "sC.Hf.yn.KL.2F");
}

#[test]
fn hibkem1_auto_gen_test_125() {
   let k = 1;
   let max_levels = 10;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "99.yd.eA.Cd.HS.Ch.58", "99.yd.eA.Cd.HS.Ch.58");
}

#[test]
fn hibkem1_auto_gen_test_126() {
   let k = 1;
   let max_levels = 10;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "bV.rT.uA.TK.kG.CR.8M.Ys", "bV.rT.uA.TK.kG.CR.8M.Ys");
}

#[test]
fn hibkem1_auto_gen_test_127() {
   let k = 1;
   let max_levels = 10;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "iR.of.9S.Q7.M7.Ge.Rp.0G.5L", "iR.of.9S.Q7.M7.Ge.Rp.0G.5L");
}

#[test]
fn hibkem1_auto_gen_test_128() {
   let k = 1;
   let max_levels = 10;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Xi.em.14.R9.sg.no.H9.1l.RS.Zm", "Xi.em.14.R9.sg.no.H9.1l.RS.Zm");
}

#[test]
fn hibkem1_auto_gen_test_129() {
   let k = 1;
   let max_levels = 50;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Iv", "Iv");
}

#[test]
fn hibkem1_auto_gen_test_130() {
   let k = 1;
   let max_levels = 50;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Lx.PQ", "Lx.PQ");
}

#[test]
fn hibkem1_auto_gen_test_131() {
   let k = 1;
   let max_levels = 50;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Ae.aG.Z5.l4.iL.UK.QW.Wm.91.oj.j0.or", "Ae.aG.Z5.l4.iL.UK.QW.Wm.91.oj.j0.or");
}

#[test]
fn hibkem1_auto_gen_test_132() {
   let k = 1;
   let max_levels = 50;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "4o.fy.Kj.lS.oV.Wt.oq.GU.W1.Ge.X2.BR.US.hv.up.lw.qF.AD.5r.5X.t3.M4.QR.5T.Yr", "4o.fy.Kj.lS.oV.Wt.oq.GU.W1.Ge.X2.BR.US.hv.up.lw.qF.AD.5r.5X.t3.M4.QR.5T.Yr");
}

#[test]
fn hibkem1_auto_gen_test_133() {
   let k = 1;
   let max_levels = 50;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "YU.Ye.Tr.Vm.a0.JA.2B.rF.bg.cb.pf.wf.4V.Jm.IX.hx.Ce.i1.v1.dp.4P.8k.Ny.j0.BC.yA.r2.Fk.Oy.rR.RT.Xi.GF.D9.hE.yD.8f", "YU.Ye.Tr.Vm.a0.JA.2B.rF.bg.cb.pf.wf.4V.Jm.IX.hx.Ce.i1.v1.dp.4P.8k.Ny.j0.BC.yA.r2.Fk.Oy.rR.RT.Xi.GF.D9.hE.yD.8f");
}

#[test]
fn hibkem1_auto_gen_test_134() {
   let k = 1;
   let max_levels = 50;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "bQ.yC.Eg.Hl.HB.9K.vs.P0.sd.au.zl.g1.cg.kI.TR.iB.Kh.BH.3E.V6.nT.qP.6L.P8.HZ.Qj.m3.Vb.9G.Cu.fa.Om.ku.uD.5T.NC.W5.O6.Ja.nA.R9.iH.Hf.K2.vE.O6.hL.5a", "bQ.yC.Eg.Hl.HB.9K.vs.P0.sd.au.zl.g1.cg.kI.TR.iB.Kh.BH.3E.V6.nT.qP.6L.P8.HZ.Qj.m3.Vb.9G.Cu.fa.Om.ku.uD.5T.NC.W5.O6.Ja.nA.R9.iH.Hf.K2.vE.O6.hL.5a");
}

#[test]
fn hibkem1_auto_gen_test_135() {
   let k = 1;
   let max_levels = 50;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Bh.y1.kS.lt.Du.WD.T7.Nb.UX.uR.OH.ng.0b.HM.st.My.JU.iB.Ze.1C.6x.zv.og.zc.BN.Wd.Lh.V5.tX.wO.3H.t9.Ga.7K.dG.7c.FI.5x.D8.qF.Rt.Xc.3b.XT.5W.vI.3W.eJ.1U", "Bh.y1.kS.lt.Du.WD.T7.Nb.UX.uR.OH.ng.0b.HM.st.My.JU.iB.Ze.1C.6x.zv.og.zc.BN.Wd.Lh.V5.tX.wO.3H.t9.Ga.7K.dG.7c.FI.5x.D8.qF.Rt.Xc.3b.XT.5W.vI.3W.eJ.1U");
}

#[test]
fn hibkem1_auto_gen_test_136() {
   let k = 1;
   let max_levels = 50;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "MW.Ox.ZV.12.Jc.sQ.kY.93.2C.ha.qO.rO.2Q.Jy.8j.Mk.qB.zK.OV.Vm.2G.SQ.9J.in.5T.z6.3a.rI.7t.jD.lo.JN.F0.4v.55.QR.RQ.wu.qw.bR.cR.Tu.TZ.mg.XN.6V.pz.uZ.jz.oa", "MW.Ox.ZV.12.Jc.sQ.kY.93.2C.ha.qO.rO.2Q.Jy.8j.Mk.qB.zK.OV.Vm.2G.SQ.9J.in.5T.z6.3a.rI.7t.jD.lo.JN.F0.4v.55.QR.RQ.wu.qw.bR.cR.Tu.TZ.mg.XN.6V.pz.uZ.jz.oa");
}

#[test]
fn hibkem1_auto_gen_test_137() {
   let k = 1;
   let max_levels = 100;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "u3", "u3");
}

#[test]
fn hibkem1_auto_gen_test_138() {
   let k = 1;
   let max_levels = 100;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "MG.Ww", "MG.Ww");
}

#[test]
fn hibkem1_auto_gen_test_139() {
   let k = 1;
   let max_levels = 100;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "8M.Zh.KH.OQ.JO.6b.2C.ve.xJ.P5.2m.n8.DH.n5.PS.9z.AE.Iw.1N.OQ.Ld.8O.hD.PF.Te", "8M.Zh.KH.OQ.JO.6b.2C.ve.xJ.P5.2m.n8.DH.n5.PS.9z.AE.Iw.1N.OQ.Ld.8O.hD.PF.Te");
}

#[test]
fn hibkem1_auto_gen_test_140() {
   let k = 1;
   let max_levels = 100;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "UE.7W.4W.IA.8D.yN.Wn.HL.sr.s7.vq.kM.59.x9.L8.3S.5I.Lg.NX.5P.vl.6N.ju.0E.26.qE.64.Ex.HH.DO.ax.fo.1w.TJ.zF.dd.VT.pi.aG.qd.Kr.0o.zy.TM.PZ.Um.yY.pb.12.4F", "UE.7W.4W.IA.8D.yN.Wn.HL.sr.s7.vq.kM.59.x9.L8.3S.5I.Lg.NX.5P.vl.6N.ju.0E.26.qE.64.Ex.HH.DO.ax.fo.1w.TJ.zF.dd.VT.pi.aG.qd.Kr.0o.zy.TM.PZ.Um.yY.pb.12.4F");
}

#[test]
fn hibkem1_auto_gen_test_141() {
   let k = 1;
   let max_levels = 100;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "UP.lU.VH.bQ.np.ew.wj.Fm.j4.OS.vj.U0.h4.43.Dw.gG.Zh.fQ.Zb.ws.U8.U9.fi.Se.G0.CJ.B4.bT.Yo.nj.f7.t6.WE.UY.RZ.CW.JB.iL.cs.Hn.Yv.kJ.g9.xM.wU.ZE.ll.FM.q7.B1.PI.T6.I4.Bq.r0.TA.NM.ht.OZ.0o.Lz.02.wH.Vz.sI.nX.sU.jv.a7.KL.jt.0u.V6.pt.WG", "UP.lU.VH.bQ.np.ew.wj.Fm.j4.OS.vj.U0.h4.43.Dw.gG.Zh.fQ.Zb.ws.U8.U9.fi.Se.G0.CJ.B4.bT.Yo.nj.f7.t6.WE.UY.RZ.CW.JB.iL.cs.Hn.Yv.kJ.g9.xM.wU.ZE.ll.FM.q7.B1.PI.T6.I4.Bq.r0.TA.NM.ht.OZ.0o.Lz.02.wH.Vz.sI.nX.sU.jv.a7.KL.jt.0u.V6.pt.WG");
}

#[test]
fn hibkem1_auto_gen_test_142() {
   let k = 1;
   let max_levels = 100;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Nt.YW.kV.Kp.el.wq.HL.Nn.wJ.8e.72.pT.v1.Cg.AV.EX.7A.t1.9y.oF.Tg.M0.8a.U3.6Y.px.lR.fd.Zh.j1.UY.fy.k5.UQ.Gu.ZL.Hx.kN.5l.uE.vY.pA.mh.yE.tv.8q.jx.9I.TG.Z6.vf.Ot.hf.rB.dU.g8.C5.no.nD.Ce.OD.3R.i2.ia.3W.ZU.KI.pN.kK.rw.2Q.Jq.LP.WU.ac.OF.RS.gT.7o.87.2b.Cn.UE.Ru.OW.m2.kX.c8.bP.0L.k2.26.u8.bX.Fs.I7.F5.jJ", "Nt.YW.kV.Kp.el.wq.HL.Nn.wJ.8e.72.pT.v1.Cg.AV.EX.7A.t1.9y.oF.Tg.M0.8a.U3.6Y.px.lR.fd.Zh.j1.UY.fy.k5.UQ.Gu.ZL.Hx.kN.5l.uE.vY.pA.mh.yE.tv.8q.jx.9I.TG.Z6.vf.Ot.hf.rB.dU.g8.C5.no.nD.Ce.OD.3R.i2.ia.3W.ZU.KI.pN.kK.rw.2Q.Jq.LP.WU.ac.OF.RS.gT.7o.87.2b.Cn.UE.Ru.OW.m2.kX.c8.bP.0L.k2.26.u8.bX.Fs.I7.F5.jJ");
}

#[test]
fn hibkem1_auto_gen_test_143() {
   let k = 1;
   let max_levels = 100;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Ly.93.5f.gC.Vs.EX.qD.k0.Zg.Li.1U.6Q.Sb.qn.f9.84.df.qn.H3.4w.Aa.1W.Ry.oh.tt.S6.6V.J1.UQ.it.90.va.OS.lA.y9.8G.Wm.Uc.wh.7d.1u.0Y.r1.Xm.An.8I.us.IU.FQ.mz.hB.4b.pU.zK.GG.fs.ZZ.K4.TS.UJ.9Z.lK.of.bF.NK.89.0U.vI.BO.80.CL.N1.mQ.re.Ft.xi.hj.Nq.m9.zJ.9e.yg.FX.qZ.Re.uM.f8.Wf.dR.oZ.vm.EI.CI.dJ.lC.9v.sL.r3.YF", "Ly.93.5f.gC.Vs.EX.qD.k0.Zg.Li.1U.6Q.Sb.qn.f9.84.df.qn.H3.4w.Aa.1W.Ry.oh.tt.S6.6V.J1.UQ.it.90.va.OS.lA.y9.8G.Wm.Uc.wh.7d.1u.0Y.r1.Xm.An.8I.us.IU.FQ.mz.hB.4b.pU.zK.GG.fs.ZZ.K4.TS.UJ.9Z.lK.of.bF.NK.89.0U.vI.BO.80.CL.N1.mQ.re.Ft.xi.hj.Nq.m9.zJ.9e.yg.FX.qZ.Re.uM.f8.Wf.dR.oZ.vm.EI.CI.dJ.lC.9v.sL.r3.YF");
}

#[test]
fn hibkem1_auto_gen_test_144() {
   let k = 1;
   let max_levels = 100;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "27.Aw.bz.Gr.VK.do.zV.d6.nc.Pm.SB.HB.NA.GB.dg.Nb.gQ.i3.hC.S4.CB.P9.d2.SK.QO.cc.qb.Tq.kh.8v.QI.49.Po.Yt.x7.dh.85.Jr.WP.sj.0R.qC.eM.vu.Go.rV.Ux.qs.BZ.Co.q0.Vt.oD.3N.9g.CJ.yQ.0O.Wo.e1.8t.C1.m2.vF.kq.R7.mZ.4s.po.eR.gR.I8.n3.xI.Qu.qG.m1.ro.El.oS.3r.y1.z4.j8.hJ.wX.4a.C9.bt.br.rL.Z8.gL.95.oJ.Cp.UY.Ml.9Z.oY", "27.Aw.bz.Gr.VK.do.zV.d6.nc.Pm.SB.HB.NA.GB.dg.Nb.gQ.i3.hC.S4.CB.P9.d2.SK.QO.cc.qb.Tq.kh.8v.QI.49.Po.Yt.x7.dh.85.Jr.WP.sj.0R.qC.eM.vu.Go.rV.Ux.qs.BZ.Co.q0.Vt.oD.3N.9g.CJ.yQ.0O.Wo.e1.8t.C1.m2.vF.kq.R7.mZ.4s.po.eR.gR.I8.n3.xI.Qu.qG.m1.ro.El.oS.3r.y1.z4.j8.hJ.wX.4a.C9.bt.br.rL.Z8.gL.95.oJ.Cp.UY.Ml.9Z.oY");
}

#[test]
fn hibkem1_auto_gen_test_145() {
   let k = 2;
   let max_levels = 1;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Y4", "Y4");
}

#[test]
fn hibkem1_auto_gen_test_146() {
   let k = 2;
   let max_levels = 2;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "cf", "cf");
}

#[test]
fn hibkem1_auto_gen_test_147() {
   let k = 2;
   let max_levels = 2;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "5c.OL", "5c.OL");
}

#[test]
fn hibkem1_auto_gen_test_148() {
   let k = 2;
   let max_levels = 4;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "0s", "0s");
}

#[test]
fn hibkem1_auto_gen_test_149() {
   let k = 2;
   let max_levels = 4;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "KR.kL", "KR.kL");
}

#[test]
fn hibkem1_auto_gen_test_150() {
   let k = 2;
   let max_levels = 4;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Qg.6N.I1", "Qg.6N.I1");
}

#[test]
fn hibkem1_auto_gen_test_151() {
   let k = 2;
   let max_levels = 4;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "vT.x9.cN.kP", "vT.x9.cN.kP");
}

#[test]
fn hibkem1_auto_gen_test_152() {
   let k = 2;
   let max_levels = 8;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "02", "02");
}

#[test]
fn hibkem1_auto_gen_test_153() {
   let k = 2;
   let max_levels = 8;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "JW.bB", "JW.bB");
}

#[test]
fn hibkem1_auto_gen_test_154() {
   let k = 2;
   let max_levels = 8;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "UL.Cf.P0.4j", "UL.Cf.P0.4j");
}

#[test]
fn hibkem1_auto_gen_test_155() {
   let k = 2;
   let max_levels = 8;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "CB.mr.7E.yR.D9.jo", "CB.mr.7E.yR.D9.jo");
}

#[test]
fn hibkem1_auto_gen_test_156() {
   let k = 2;
   let max_levels = 8;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "nj.81.sa.7B.D5.mz.Dm", "nj.81.sa.7B.D5.mz.Dm");
}

#[test]
fn hibkem1_auto_gen_test_157() {
   let k = 2;
   let max_levels = 8;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "NN.gq.UF.Pb.Y9.0b.Dn.b1", "NN.gq.UF.Pb.Y9.0b.Dn.b1");
}

#[test]
fn hibkem1_auto_gen_test_158() {
   let k = 2;
   let max_levels = 10;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "nR", "nR");
}

#[test]
fn hibkem1_auto_gen_test_159() {
   let k = 2;
   let max_levels = 10;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "DC.Nb", "DC.Nb");
}

#[test]
fn hibkem1_auto_gen_test_160() {
   let k = 2;
   let max_levels = 10;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "bh.5F.tE.cy.Sg", "bh.5F.tE.cy.Sg");
}

#[test]
fn hibkem1_auto_gen_test_161() {
   let k = 2;
   let max_levels = 10;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Z2.mm.Bk.Yo.gH.4j.bt", "Z2.mm.Bk.Yo.gH.4j.bt");
}

#[test]
fn hibkem1_auto_gen_test_162() {
   let k = 2;
   let max_levels = 10;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "6p.el.5U.Tb.Xq.xL.jz.XP", "6p.el.5U.Tb.Xq.xL.jz.XP");
}

#[test]
fn hibkem1_auto_gen_test_163() {
   let k = 2;
   let max_levels = 10;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "xV.Na.Ei.fU.L0.oJ.rR.vv.pJ", "xV.Na.Ei.fU.L0.oJ.rR.vv.pJ");
}

#[test]
fn hibkem1_auto_gen_test_164() {
   let k = 2;
   let max_levels = 10;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "df.pm.rm.Gv.7r.ZN.1k.CM.Ax.VG", "df.pm.rm.Gv.7r.ZN.1k.CM.Ax.VG");
}

#[test]
fn hibkem1_auto_gen_test_165() {
   let k = 2;
   let max_levels = 50;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "t2", "t2");
}

#[test]
fn hibkem1_auto_gen_test_166() {
   let k = 2;
   let max_levels = 50;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "zi.R5", "zi.R5");
}

#[test]
fn hibkem1_auto_gen_test_167() {
   let k = 2;
   let max_levels = 50;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "yf.eU.99.fR.Ak.Ly.wU.VK.Wr.Yi.By.bk", "yf.eU.99.fR.Ak.Ly.wU.VK.Wr.Yi.By.bk");
}

#[test]
fn hibkem1_auto_gen_test_168() {
   let k = 2;
   let max_levels = 50;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "aQ.nA.p7.aG.R7.Sz.Qv.eO.o2.eE.Hs.On.ba.PE.wU.78.kW.Oe.PX.UE.Ge.8y.Xc.en.5i", "aQ.nA.p7.aG.R7.Sz.Qv.eO.o2.eE.Hs.On.ba.PE.wU.78.kW.Oe.PX.UE.Ge.8y.Xc.en.5i");
}

#[test]
fn hibkem1_auto_gen_test_169() {
   let k = 2;
   let max_levels = 50;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "oI.ZH.ZJ.Hz.wZ.as.td.GR.qt.Y9.9X.LU.Lx.cH.Jy.DA.z2.CV.Nm.1N.Kv.Gg.Uz.We.B5.J4.9o.g9.Gk.Bm.fS.xM.4x.JI.hL.3I.Db", "oI.ZH.ZJ.Hz.wZ.as.td.GR.qt.Y9.9X.LU.Lx.cH.Jy.DA.z2.CV.Nm.1N.Kv.Gg.Uz.We.B5.J4.9o.g9.Gk.Bm.fS.xM.4x.JI.hL.3I.Db");
}

#[test]
fn hibkem1_auto_gen_test_170() {
   let k = 2;
   let max_levels = 50;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Ie.FL.2r.Gq.kv.Au.SH.rB.O4.O5.M4.Nd.ec.OD.5h.xh.By.Xx.m2.pg.Q6.pv.jl.JQ.F8.O7.nT.Xa.YJ.wa.JR.Is.VH.3P.KU.BP.F4.z3.t9.9j.na.mA.Il.mv.h8.RK.Cy.ug", "Ie.FL.2r.Gq.kv.Au.SH.rB.O4.O5.M4.Nd.ec.OD.5h.xh.By.Xx.m2.pg.Q6.pv.jl.JQ.F8.O7.nT.Xa.YJ.wa.JR.Is.VH.3P.KU.BP.F4.z3.t9.9j.na.mA.Il.mv.h8.RK.Cy.ug");
}

#[test]
fn hibkem1_auto_gen_test_171() {
   let k = 2;
   let max_levels = 50;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "WC.mv.NC.WI.RX.jX.6v.Oy.dS.rt.jD.EP.P8.YD.uA.kN.4R.WT.0D.3e.kO.Os.bi.uK.PT.Rl.9L.0d.dc.IB.sp.Ph.es.tp.kz.an.Gz.DA.3n.wK.hb.f6.yg.Dv.Kb.Yi.rN.zR.4J", "WC.mv.NC.WI.RX.jX.6v.Oy.dS.rt.jD.EP.P8.YD.uA.kN.4R.WT.0D.3e.kO.Os.bi.uK.PT.Rl.9L.0d.dc.IB.sp.Ph.es.tp.kz.an.Gz.DA.3n.wK.hb.f6.yg.Dv.Kb.Yi.rN.zR.4J");
}

#[test]
fn hibkem1_auto_gen_test_172() {
   let k = 2;
   let max_levels = 50;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "GR.FR.l3.xx.8E.cf.bg.47.kj.Wa.YH.np.rE.vn.xD.YB.I6.0Z.TX.SV.jC.WM.yB.M6.30.Qk.Jz.LF.2l.b4.Dr.Sf.qg.s5.oA.Bu.jq.Ng.Dp.La.EA.wS.nj.Gs.5B.13.Zb.ue.sc.q8", "GR.FR.l3.xx.8E.cf.bg.47.kj.Wa.YH.np.rE.vn.xD.YB.I6.0Z.TX.SV.jC.WM.yB.M6.30.Qk.Jz.LF.2l.b4.Dr.Sf.qg.s5.oA.Bu.jq.Ng.Dp.La.EA.wS.nj.Gs.5B.13.Zb.ue.sc.q8");
}

#[test]
fn hibkem1_auto_gen_test_173() {
   let k = 2;
   let max_levels = 100;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "o9", "o9");
}

#[test]
fn hibkem1_auto_gen_test_174() {
   let k = 2;
   let max_levels = 100;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Ya.ef", "Ya.ef");
}

#[test]
fn hibkem1_auto_gen_test_175() {
   let k = 2;
   let max_levels = 100;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "WI.oW.SM.ck.DD.5z.Dw.fl.jg.n6.rf.1B.Yq.zh.Hv.Es.qa.Bn.ce.C5.QU.Fu.zI.ti.hS", "WI.oW.SM.ck.DD.5z.Dw.fl.jg.n6.rf.1B.Yq.zh.Hv.Es.qa.Bn.ce.C5.QU.Fu.zI.ti.hS");
}

#[test]
fn hibkem1_auto_gen_test_176() {
   let k = 2;
   let max_levels = 100;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "1c.UX.Y0.Bj.KX.uo.Qe.Vb.X5.zF.nd.is.UQ.g8.TH.1m.cC.Pt.UY.Xb.ge.lK.t9.gh.1k.yu.9g.wH.1B.BE.J2.yO.Up.ND.oZ.O2.gw.vf.xc.Y4.R0.C2.5W.8M.Wg.rK.UY.NJ.W6.2t", "1c.UX.Y0.Bj.KX.uo.Qe.Vb.X5.zF.nd.is.UQ.g8.TH.1m.cC.Pt.UY.Xb.ge.lK.t9.gh.1k.yu.9g.wH.1B.BE.J2.yO.Up.ND.oZ.O2.gw.vf.xc.Y4.R0.C2.5W.8M.Wg.rK.UY.NJ.W6.2t");
}

#[test]
fn hibkem1_auto_gen_test_177() {
   let k = 2;
   let max_levels = 100;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "SG.bf.TW.Bj.rV.nb.Tp.6n.dx.sz.VB.Q5.wh.pt.mM.Di.tS.Na.vx.Vi.IC.JY.BG.Cb.yy.rH.PR.n3.Nj.1A.l8.HL.Hf.hf.1z.Pj.H5.yn.pY.JG.AM.dL.XI.3P.q0.lY.VI.3H.L2.FR.KN.GC.t4.e6.pu.Z5.yg.Uk.HT.L5.9j.kn.t1.SB.Cf.Xv.ZE.13.10.Rf.4W.gn.db.8x.Ba", "SG.bf.TW.Bj.rV.nb.Tp.6n.dx.sz.VB.Q5.wh.pt.mM.Di.tS.Na.vx.Vi.IC.JY.BG.Cb.yy.rH.PR.n3.Nj.1A.l8.HL.Hf.hf.1z.Pj.H5.yn.pY.JG.AM.dL.XI.3P.q0.lY.VI.3H.L2.FR.KN.GC.t4.e6.pu.Z5.yg.Uk.HT.L5.9j.kn.t1.SB.Cf.Xv.ZE.13.10.Rf.4W.gn.db.8x.Ba");
}

#[test]
fn hibkem1_auto_gen_test_178() {
   let k = 2;
   let max_levels = 100;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "v0.5A.E8.6j.ch.XV.uo.59.4T.Zy.3G.p2.W7.Gl.SW.96.b4.BM.AP.Q5.pq.ta.Fj.zz.UA.Ku.5k.Jq.ME.OM.M4.9q.s9.Ta.rG.Yj.tc.rw.Rt.SD.F0.IQ.Ho.BJ.Id.I4.er.sA.2x.Kq.kw.pU.Dd.fA.rH.HO.Hf.l2.kc.7I.Mp.1z.2C.AJ.vB.Yr.V6.T8.cn.pS.4o.su.p0.qz.tm.HF.Qe.eK.AA.Re.LM.To.vU.pG.VC.Wn.zx.kE.9j.7i.JV.uL.JB.vY.lI.nC.PY.Pd", "v0.5A.E8.6j.ch.XV.uo.59.4T.Zy.3G.p2.W7.Gl.SW.96.b4.BM.AP.Q5.pq.ta.Fj.zz.UA.Ku.5k.Jq.ME.OM.M4.9q.s9.Ta.rG.Yj.tc.rw.Rt.SD.F0.IQ.Ho.BJ.Id.I4.er.sA.2x.Kq.kw.pU.Dd.fA.rH.HO.Hf.l2.kc.7I.Mp.1z.2C.AJ.vB.Yr.V6.T8.cn.pS.4o.su.p0.qz.tm.HF.Qe.eK.AA.Re.LM.To.vU.pG.VC.Wn.zx.kE.9j.7i.JV.uL.JB.vY.lI.nC.PY.Pd");
}

#[test]
fn hibkem1_auto_gen_test_179() {
   let k = 2;
   let max_levels = 100;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "9B.eP.CQ.8f.UJ.io.uP.py.z2.PU.Ii.ro.pK.p5.mP.E9.4c.M8.Yb.Dq.vM.Ht.nb.dM.Ss.8X.by.BR.2Y.Rr.Cl.0a.oJ.N6.Tr.DF.PB.Fn.KP.jk.N6.pW.qa.vy.59.v0.NK.aI.W2.XJ.tp.zP.8c.gz.3j.fx.9T.Hw.lg.JT.B2.tB.wp.vY.NE.iV.kb.HK.eB.9E.py.Ty.0a.Oa.Zl.ZK.XT.D7.5G.5A.Q1.Vy.o6.NB.vr.OP.N1.M7.iV.Sm.2Z.dP.4w.5x.XQ.Sl.Az.mL.OZ", "9B.eP.CQ.8f.UJ.io.uP.py.z2.PU.Ii.ro.pK.p5.mP.E9.4c.M8.Yb.Dq.vM.Ht.nb.dM.Ss.8X.by.BR.2Y.Rr.Cl.0a.oJ.N6.Tr.DF.PB.Fn.KP.jk.N6.pW.qa.vy.59.v0.NK.aI.W2.XJ.tp.zP.8c.gz.3j.fx.9T.Hw.lg.JT.B2.tB.wp.vY.NE.iV.kb.HK.eB.9E.py.Ty.0a.Oa.Zl.ZK.XT.D7.5G.5A.Q1.Vy.o6.NB.vr.OP.N1.M7.iV.Sm.2Z.dP.4w.5x.XQ.Sl.Az.mL.OZ");
}

#[test]
fn hibkem1_auto_gen_test_180() {
   let k = 2;
   let max_levels = 100;
   let gamma = 1;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "c9.TE.qw.rp.Bc.8W.Ne.Zw.Tv.II.gX.4Y.Wq.MV.NX.oV.Am.Au.Zw.us.RI.49.Dn.A3.AU.L7.Ve.pF.8V.hL.HZ.bQ.JZ.JK.yk.Ue.b7.Wd.ML.J0.uV.Eu.Qk.NW.jW.0a.4u.y8.ql.VK.QC.EW.FA.Fe.fz.We.bG.tf.yG.ir.at.1l.5r.lj.y9.Od.u3.TJ.Yu.xr.6l.Q7.1H.TG.mL.3S.E5.GX.7W.ke.UU.ds.VR.bG.vz.hK.VT.OG.1l.hI.ao.aq.GG.UA.r2.mw.EJ.BY.a0.lR", "c9.TE.qw.rp.Bc.8W.Ne.Zw.Tv.II.gX.4Y.Wq.MV.NX.oV.Am.Au.Zw.us.RI.49.Dn.A3.AU.L7.Ve.pF.8V.hL.HZ.bQ.JZ.JK.yk.Ue.b7.Wd.ML.J0.uV.Eu.Qk.NW.jW.0a.4u.y8.ql.VK.QC.EW.FA.Fe.fz.We.bG.tf.yG.ir.at.1l.5r.lj.y9.Od.u3.TJ.Yu.xr.6l.Q7.1H.TG.mL.3S.E5.GX.7W.ke.UU.ds.VR.bG.vz.hK.VT.OG.1l.hI.ao.aq.GG.UA.r2.mw.EJ.BY.a0.lR");
}

#[test]
fn hibkem1_auto_gen_test_181() {
   let k = 2;
   let max_levels = 1;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "r8", "r8");
}

#[test]
fn hibkem1_auto_gen_test_182() {
   let k = 2;
   let max_levels = 2;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "2B", "2B");
}

#[test]
fn hibkem1_auto_gen_test_183() {
   let k = 2;
   let max_levels = 2;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "PL.SC", "PL.SC");
}

#[test]
fn hibkem1_auto_gen_test_184() {
   let k = 2;
   let max_levels = 4;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "qO", "qO");
}

#[test]
fn hibkem1_auto_gen_test_185() {
   let k = 2;
   let max_levels = 4;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "re.bT", "re.bT");
}

#[test]
fn hibkem1_auto_gen_test_186() {
   let k = 2;
   let max_levels = 4;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "F5.t6.z4", "F5.t6.z4");
}

#[test]
fn hibkem1_auto_gen_test_187() {
   let k = 2;
   let max_levels = 4;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "zE.90.VV.FE", "zE.90.VV.FE");
}

#[test]
fn hibkem1_auto_gen_test_188() {
   let k = 2;
   let max_levels = 8;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "tX", "tX");
}

#[test]
fn hibkem1_auto_gen_test_189() {
   let k = 2;
   let max_levels = 8;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "eF.w9", "eF.w9");
}

#[test]
fn hibkem1_auto_gen_test_190() {
   let k = 2;
   let max_levels = 8;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "rt.y4.t3.lA", "rt.y4.t3.lA");
}

#[test]
fn hibkem1_auto_gen_test_191() {
   let k = 2;
   let max_levels = 8;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "VT.mm.0T.W1.CF.2s", "VT.mm.0T.W1.CF.2s");
}

#[test]
fn hibkem1_auto_gen_test_192() {
   let k = 2;
   let max_levels = 8;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "rd.yZ.zj.O1.5x.eh.Sf", "rd.yZ.zj.O1.5x.eh.Sf");
}

#[test]
fn hibkem1_auto_gen_test_193() {
   let k = 2;
   let max_levels = 8;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "mo.8e.XE.zM.o0.4e.V1.9Q", "mo.8e.XE.zM.o0.4e.V1.9Q");
}

#[test]
fn hibkem1_auto_gen_test_194() {
   let k = 2;
   let max_levels = 10;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Ri", "Ri");
}

#[test]
fn hibkem1_auto_gen_test_195() {
   let k = 2;
   let max_levels = 10;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "K0.KV", "K0.KV");
}

#[test]
fn hibkem1_auto_gen_test_196() {
   let k = 2;
   let max_levels = 10;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "iU.Cf.OZ.RG.oI", "iU.Cf.OZ.RG.oI");
}

#[test]
fn hibkem1_auto_gen_test_197() {
   let k = 2;
   let max_levels = 10;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "FO.nq.Eb.Ls.j0.Xn.Bo", "FO.nq.Eb.Ls.j0.Xn.Bo");
}

#[test]
fn hibkem1_auto_gen_test_198() {
   let k = 2;
   let max_levels = 10;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "VY.Bl.Kg.jY.iU.ic.D0.IE", "VY.Bl.Kg.jY.iU.ic.D0.IE");
}

#[test]
fn hibkem1_auto_gen_test_199() {
   let k = 2;
   let max_levels = 10;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "N3.Eb.Nh.zg.kW.6G.Yu.sM.eB", "N3.Eb.Nh.zg.kW.6G.Yu.sM.eB");
}

#[test]
fn hibkem1_auto_gen_test_200() {
   let k = 2;
   let max_levels = 10;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Ky.Tc.aH.Id.mX.os.e0.M8.e7.4n", "Ky.Tc.aH.Id.mX.os.e0.M8.e7.4n");
}

#[test]
fn hibkem1_auto_gen_test_201() {
   let k = 2;
   let max_levels = 50;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "3V", "3V");
}

#[test]
fn hibkem1_auto_gen_test_202() {
   let k = 2;
   let max_levels = 50;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "dY.x6", "dY.x6");
}

#[test]
fn hibkem1_auto_gen_test_203() {
   let k = 2;
   let max_levels = 50;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "YK.9g.Jv.eL.98.YS.Mm.sk.SG.8z.DD.K9", "YK.9g.Jv.eL.98.YS.Mm.sk.SG.8z.DD.K9");
}

#[test]
fn hibkem1_auto_gen_test_204() {
   let k = 2;
   let max_levels = 50;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "8A.H8.19.Ts.vG.RX.1c.xn.mk.Rp.05.PB.RN.V6.kQ.77.F4.2I.4Z.0y.sH.b2.Fy.ps.no", "8A.H8.19.Ts.vG.RX.1c.xn.mk.Rp.05.PB.RN.V6.kQ.77.F4.2I.4Z.0y.sH.b2.Fy.ps.no");
}

#[test]
fn hibkem1_auto_gen_test_205() {
   let k = 2;
   let max_levels = 50;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Xk.2i.yG.3Y.qF.Il.R4.co.OR.al.No.Xc.Of.Rs.XQ.Ii.5B.3i.zE.Ze.26.dI.t2.yE.rX.5X.0L.A2.lu.bn.F1.GL.7Z.Ur.oQ.qK.92", "Xk.2i.yG.3Y.qF.Il.R4.co.OR.al.No.Xc.Of.Rs.XQ.Ii.5B.3i.zE.Ze.26.dI.t2.yE.rX.5X.0L.A2.lu.bn.F1.GL.7Z.Ur.oQ.qK.92");
}

#[test]
fn hibkem1_auto_gen_test_206() {
   let k = 2;
   let max_levels = 50;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "id.rS.ku.AT.ss.QN.tN.8V.nW.9L.AJ.dD.AX.Ow.7c.q5.0g.Og.5y.ur.ni.XJ.2f.sC.f0.y1.rq.cM.jY.Gj.m7.8w.qm.cJ.4t.W3.js.G8.Mj.BN.nK.I6.p5.xY.T9.Vi.xm.um", "id.rS.ku.AT.ss.QN.tN.8V.nW.9L.AJ.dD.AX.Ow.7c.q5.0g.Og.5y.ur.ni.XJ.2f.sC.f0.y1.rq.cM.jY.Gj.m7.8w.qm.cJ.4t.W3.js.G8.Mj.BN.nK.I6.p5.xY.T9.Vi.xm.um");
}

#[test]
fn hibkem1_auto_gen_test_207() {
   let k = 2;
   let max_levels = 50;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "ne.wu.Z5.pc.je.Dl.Rv.xU.rv.Ux.9r.7g.Xo.Pb.3M.lv.Fo.Ye.qM.it.po.RK.SM.ap.36.ZP.DI.LA.yJ.YT.R3.6w.sD.57.vK.gX.d2.aI.h6.CF.Ka.DC.TV.ID.K4.Jc.1C.U8.tj", "ne.wu.Z5.pc.je.Dl.Rv.xU.rv.Ux.9r.7g.Xo.Pb.3M.lv.Fo.Ye.qM.it.po.RK.SM.ap.36.ZP.DI.LA.yJ.YT.R3.6w.sD.57.vK.gX.d2.aI.h6.CF.Ka.DC.TV.ID.K4.Jc.1C.U8.tj");
}

#[test]
fn hibkem1_auto_gen_test_208() {
   let k = 2;
   let max_levels = 50;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "8U.er.U3.NX.Ds.FY.2Q.rp.re.Zd.d2.ny.7F.p9.BE.aa.T9.ES.eF.eQ.LC.YG.ZD.Rx.g5.NR.jj.lu.B8.7k.wA.o1.89.FU.9b.zf.ln.Sy.y6.oK.cs.OY.Up.Gz.a3.HW.oD.bd.3V.Kb", "8U.er.U3.NX.Ds.FY.2Q.rp.re.Zd.d2.ny.7F.p9.BE.aa.T9.ES.eF.eQ.LC.YG.ZD.Rx.g5.NR.jj.lu.B8.7k.wA.o1.89.FU.9b.zf.ln.Sy.y6.oK.cs.OY.Up.Gz.a3.HW.oD.bd.3V.Kb");
}

#[test]
fn hibkem1_auto_gen_test_209() {
   let k = 2;
   let max_levels = 100;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "ZQ", "ZQ");
}

#[test]
fn hibkem1_auto_gen_test_210() {
   let k = 2;
   let max_levels = 100;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "k7.Yi", "k7.Yi");
}

#[test]
fn hibkem1_auto_gen_test_211() {
   let k = 2;
   let max_levels = 100;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Ju.NX.To.SR.ky.Ck.Of.hu.Zq.2l.Sk.q5.IN.4G.Pc.S3.NH.XT.9j.RP.t4.rT.IZ.4M.Av", "Ju.NX.To.SR.ky.Ck.Of.hu.Zq.2l.Sk.q5.IN.4G.Pc.S3.NH.XT.9j.RP.t4.rT.IZ.4M.Av");
}

#[test]
fn hibkem1_auto_gen_test_212() {
   let k = 2;
   let max_levels = 100;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "vD.Zf.jJ.IJ.yZ.Ni.3O.Ee.vw.w1.Ks.NH.Hq.jO.EU.0k.U0.ar.4V.nB.rd.wF.zL.05.Ll.bC.nd.wf.Oz.xr.op.gh.YR.X8.dV.Jt.yZ.dS.m6.ZJ.dV.9a.1G.Hm.cE.ml.b6.5X.bd.44", "vD.Zf.jJ.IJ.yZ.Ni.3O.Ee.vw.w1.Ks.NH.Hq.jO.EU.0k.U0.ar.4V.nB.rd.wF.zL.05.Ll.bC.nd.wf.Oz.xr.op.gh.YR.X8.dV.Jt.yZ.dS.m6.ZJ.dV.9a.1G.Hm.cE.ml.b6.5X.bd.44");
}

#[test]
fn hibkem1_auto_gen_test_213() {
   let k = 2;
   let max_levels = 100;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "m7.yl.Pg.8n.iV.rg.dm.I0.fV.Z7.3F.Ia.5g.B6.3f.Uz.BY.Z8.fg.8K.dQ.0M.Kr.1a.HC.xI.Nb.mZ.Cz.6g.8R.ju.kM.1L.20.Sb.no.v6.iA.79.81.OP.y3.di.lv.uT.rL.5H.It.Wi.W6.pA.VO.XD.Cr.KD.yc.y7.q1.6t.Cz.ao.3t.9f.Nz.WT.eK.Jo.7j.b4.sH.Jn.Pu.I9.Xj", "m7.yl.Pg.8n.iV.rg.dm.I0.fV.Z7.3F.Ia.5g.B6.3f.Uz.BY.Z8.fg.8K.dQ.0M.Kr.1a.HC.xI.Nb.mZ.Cz.6g.8R.ju.kM.1L.20.Sb.no.v6.iA.79.81.OP.y3.di.lv.uT.rL.5H.It.Wi.W6.pA.VO.XD.Cr.KD.yc.y7.q1.6t.Cz.ao.3t.9f.Nz.WT.eK.Jo.7j.b4.sH.Jn.Pu.I9.Xj");
}

#[test]
fn hibkem1_auto_gen_test_214() {
   let k = 2;
   let max_levels = 100;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "z5.S8.jL.qa.4n.pd.ha.L9.5u.z2.nO.Vs.Tk.Nr.iS.rp.a8.sm.se.7H.zd.TM.91.TF.76.Sk.mJ.4a.2Q.vq.Ra.oI.cE.hN.Si.8G.pe.be.vW.jy.tn.Jm.Gz.wO.fg.P2.FA.zk.eK.HJ.cL.YZ.39.sQ.80.pw.Rp.aK.5w.fb.K5.Jt.ME.Oy.qf.nb.VO.AS.sm.xu.pJ.Dj.vn.Du.NS.Ux.ov.nJ.w0.3b.Nl.VB.Ub.OJ.km.6Q.Vq.R8.yr.sq.Mw.W4.3M.we.Gm.v8.ye.1u", "z5.S8.jL.qa.4n.pd.ha.L9.5u.z2.nO.Vs.Tk.Nr.iS.rp.a8.sm.se.7H.zd.TM.91.TF.76.Sk.mJ.4a.2Q.vq.Ra.oI.cE.hN.Si.8G.pe.be.vW.jy.tn.Jm.Gz.wO.fg.P2.FA.zk.eK.HJ.cL.YZ.39.sQ.80.pw.Rp.aK.5w.fb.K5.Jt.ME.Oy.qf.nb.VO.AS.sm.xu.pJ.Dj.vn.Du.NS.Ux.ov.nJ.w0.3b.Nl.VB.Ub.OJ.km.6Q.Vq.R8.yr.sq.Mw.W4.3M.we.Gm.v8.ye.1u");
}

#[test]
fn hibkem1_auto_gen_test_215() {
   let k = 2;
   let max_levels = 100;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "3j.Ii.dv.Fa.KA.1c.RA.o5.9W.Nw.Hx.wp.dr.PL.u0.Tr.LJ.6U.fE.6B.X1.fq.rj.IG.r6.La.JT.Mq.4n.fd.yB.7C.Xj.tV.pL.OR.FX.7V.Vc.pV.Ws.rg.nq.qE.3u.hz.uH.Nd.Eu.Vg.pZ.fK.Tl.xF.ee.Rl.xS.sm.a4.81.ds.VH.Y5.vd.2k.pS.Rs.eX.kh.En.O5.jV.Bl.OD.iy.dg.LI.zF.DK.pQ.Bs.DS.yE.nZ.ZR.Mv.9G.Wd.fy.xQ.zT.qf.NG.JX.Xp.kN.jZ.ou.qe", "3j.Ii.dv.Fa.KA.1c.RA.o5.9W.Nw.Hx.wp.dr.PL.u0.Tr.LJ.6U.fE.6B.X1.fq.rj.IG.r6.La.JT.Mq.4n.fd.yB.7C.Xj.tV.pL.OR.FX.7V.Vc.pV.Ws.rg.nq.qE.3u.hz.uH.Nd.Eu.Vg.pZ.fK.Tl.xF.ee.Rl.xS.sm.a4.81.ds.VH.Y5.vd.2k.pS.Rs.eX.kh.En.O5.jV.Bl.OD.iy.dg.LI.zF.DK.pQ.Bs.DS.yE.nZ.ZR.Mv.9G.Wd.fy.xQ.zT.qf.NG.JX.Xp.kN.jZ.ou.qe");
}

#[test]
fn hibkem1_auto_gen_test_216() {
   let k = 2;
   let max_levels = 100;
   let gamma = 4;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "zy.3P.Xz.a3.OB.xZ.Ar.IO.G5.Bf.Gx.EV.IL.WJ.xX.dq.2l.5z.bQ.3U.or.dM.Rd.cF.aR.Bn.oo.Rm.mK.qv.Qw.dp.YL.3X.Dk.6L.Fa.e1.Ww.RV.P7.Xk.OR.or.c9.gR.SN.Wr.to.Gl.7Y.W5.k7.Be.5v.FN.X5.SK.QY.KA.FA.Ro.i0.tk.GQ.ce.2s.tD.i2.AY.H4.E3.Bg.Qb.Y1.Qf.pq.Kv.rE.CD.bE.2p.ct.Pp.1i.QZ.LK.XW.BD.mE.eL.MT.Xv.LY.vG.05.oa.ra.zw.CW", "zy.3P.Xz.a3.OB.xZ.Ar.IO.G5.Bf.Gx.EV.IL.WJ.xX.dq.2l.5z.bQ.3U.or.dM.Rd.cF.aR.Bn.oo.Rm.mK.qv.Qw.dp.YL.3X.Dk.6L.Fa.e1.Ww.RV.P7.Xk.OR.or.c9.gR.SN.Wr.to.Gl.7Y.W5.k7.Be.5v.FN.X5.SK.QY.KA.FA.Ro.i0.tk.GQ.ce.2s.tD.i2.AY.H4.E3.Bg.Qb.Y1.Qf.pq.Kv.rE.CD.bE.2p.ct.Pp.1i.QZ.LK.XW.BD.mE.eL.MT.Xv.LY.vG.05.oa.ra.zw.CW");
}

#[test]
fn hibkem1_auto_gen_test_217() {
   let k = 2;
   let max_levels = 1;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "st", "st");
}

#[test]
fn hibkem1_auto_gen_test_218() {
   let k = 2;
   let max_levels = 2;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "3N", "3N");
}

#[test]
fn hibkem1_auto_gen_test_219() {
   let k = 2;
   let max_levels = 2;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "6m.2D", "6m.2D");
}

#[test]
fn hibkem1_auto_gen_test_220() {
   let k = 2;
   let max_levels = 4;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "BR", "BR");
}

#[test]
fn hibkem1_auto_gen_test_221() {
   let k = 2;
   let max_levels = 4;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Un.hn", "Un.hn");
}

#[test]
fn hibkem1_auto_gen_test_222() {
   let k = 2;
   let max_levels = 4;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "zx.bu.1T", "zx.bu.1T");
}

#[test]
fn hibkem1_auto_gen_test_223() {
   let k = 2;
   let max_levels = 4;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Em.a9.Fv.1l", "Em.a9.Fv.1l");
}

#[test]
fn hibkem1_auto_gen_test_224() {
   let k = 2;
   let max_levels = 8;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "oK", "oK");
}

#[test]
fn hibkem1_auto_gen_test_225() {
   let k = 2;
   let max_levels = 8;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "U0.hK", "U0.hK");
}

#[test]
fn hibkem1_auto_gen_test_226() {
   let k = 2;
   let max_levels = 8;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "kV.eN.0h.HM", "kV.eN.0h.HM");
}

#[test]
fn hibkem1_auto_gen_test_227() {
   let k = 2;
   let max_levels = 8;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "LU.zS.LT.Qi.yg.rR", "LU.zS.LT.Qi.yg.rR");
}

#[test]
fn hibkem1_auto_gen_test_228() {
   let k = 2;
   let max_levels = 8;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "CY.Ox.Xm.qa.Qu.Ut.pu", "CY.Ox.Xm.qa.Qu.Ut.pu");
}

#[test]
fn hibkem1_auto_gen_test_229() {
   let k = 2;
   let max_levels = 8;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Oa.RV.Ow.sd.Zy.e0.Il.QN", "Oa.RV.Ow.sd.Zy.e0.Il.QN");
}

#[test]
fn hibkem1_auto_gen_test_230() {
   let k = 2;
   let max_levels = 10;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "lg", "lg");
}

#[test]
fn hibkem1_auto_gen_test_231() {
   let k = 2;
   let max_levels = 10;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "JX.ga", "JX.ga");
}

#[test]
fn hibkem1_auto_gen_test_232() {
   let k = 2;
   let max_levels = 10;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "20.Kq.yF.XF.nn", "20.Kq.yF.XF.nn");
}

#[test]
fn hibkem1_auto_gen_test_233() {
   let k = 2;
   let max_levels = 10;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Pi.hY.ci.d0.IV.bM.Wc", "Pi.hY.ci.d0.IV.bM.Wc");
}

#[test]
fn hibkem1_auto_gen_test_234() {
   let k = 2;
   let max_levels = 10;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "sY.wQ.dL.0Q.Fz.0L.In.Fi", "sY.wQ.dL.0Q.Fz.0L.In.Fi");
}

#[test]
fn hibkem1_auto_gen_test_235() {
   let k = 2;
   let max_levels = 10;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "wT.ob.IY.Ic.qs.2Q.ks.5a.tt", "wT.ob.IY.Ic.qs.2Q.ks.5a.tt");
}

#[test]
fn hibkem1_auto_gen_test_236() {
   let k = 2;
   let max_levels = 10;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "0t.xn.G2.pP.YF.oc.SB.ql.G1.Mo", "0t.xn.G2.pP.YF.oc.SB.ql.G1.Mo");
}

#[test]
fn hibkem1_auto_gen_test_237() {
   let k = 2;
   let max_levels = 50;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Nb", "Nb");
}

#[test]
fn hibkem1_auto_gen_test_238() {
   let k = 2;
   let max_levels = 50;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "CE.UG", "CE.UG");
}

#[test]
fn hibkem1_auto_gen_test_239() {
   let k = 2;
   let max_levels = 50;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "dk.hU.Wu.hk.rH.cE.HQ.xd.5x.Dy.zp.FO", "dk.hU.Wu.hk.rH.cE.HQ.xd.5x.Dy.zp.FO");
}

#[test]
fn hibkem1_auto_gen_test_240() {
   let k = 2;
   let max_levels = 50;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "TM.qa.3G.I7.3E.PF.8b.Dp.ff.h9.3v.kv.ux.ep.w2.m4.61.96.MQ.2y.gM.Gk.bZ.xO.Pe", "TM.qa.3G.I7.3E.PF.8b.Dp.ff.h9.3v.kv.ux.ep.w2.m4.61.96.MQ.2y.gM.Gk.bZ.xO.Pe");
}

#[test]
fn hibkem1_auto_gen_test_241() {
   let k = 2;
   let max_levels = 50;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "RD.ko.P1.B6.R3.oF.Nh.Ep.YM.sy.Xj.VH.GD.uT.c9.Ee.j0.KD.Ri.Xj.aE.zW.RG.yK.a1.Xi.0t.VR.I9.zO.oJ.NE.SV.j8.13.Am.az", "RD.ko.P1.B6.R3.oF.Nh.Ep.YM.sy.Xj.VH.GD.uT.c9.Ee.j0.KD.Ri.Xj.aE.zW.RG.yK.a1.Xi.0t.VR.I9.zO.oJ.NE.SV.j8.13.Am.az");
}

#[test]
fn hibkem1_auto_gen_test_242() {
   let k = 2;
   let max_levels = 50;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Jj.RX.p8.kJ.gP.AV.Od.Qj.XZ.IB.8e.xR.R9.BA.MA.E3.TE.Km.gZ.rA.MK.bV.7G.27.XI.5w.Z2.Ic.NS.hs.EL.Zt.bK.SW.xT.qK.H1.QN.Pf.Yv.AE.wa.71.Gh.s1.uk.Rd.kR", "Jj.RX.p8.kJ.gP.AV.Od.Qj.XZ.IB.8e.xR.R9.BA.MA.E3.TE.Km.gZ.rA.MK.bV.7G.27.XI.5w.Z2.Ic.NS.hs.EL.Zt.bK.SW.xT.qK.H1.QN.Pf.Yv.AE.wa.71.Gh.s1.uk.Rd.kR");
}

#[test]
fn hibkem1_auto_gen_test_243() {
   let k = 2;
   let max_levels = 50;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Ui.Qf.B0.kA.Iy.hD.AJ.Ow.cT.Kw.7u.2S.V7.oh.bR.Jb.lg.5t.eI.DY.lG.QM.at.Tq.Qw.Ub.aG.YU.fo.Q6.6p.vw.Y4.Ft.at.YQ.kl.yA.3M.en.Xu.au.Yn.oV.iS.F6.p7.7C.HP", "Ui.Qf.B0.kA.Iy.hD.AJ.Ow.cT.Kw.7u.2S.V7.oh.bR.Jb.lg.5t.eI.DY.lG.QM.at.Tq.Qw.Ub.aG.YU.fo.Q6.6p.vw.Y4.Ft.at.YQ.kl.yA.3M.en.Xu.au.Yn.oV.iS.F6.p7.7C.HP");
}

#[test]
fn hibkem1_auto_gen_test_244() {
   let k = 2;
   let max_levels = 50;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "WN.T7.nQ.QV.7S.nb.Eg.Mf.PQ.RV.ZL.Ac.jK.Vx.4A.va.sg.qK.5x.u9.Y3.EG.Zz.wr.YJ.dJ.hV.HO.0K.RY.ob.JD.di.Ty.Iq.Nm.xR.pE.fw.DM.q6.JP.Fz.pn.ho.LV.HQ.Y2.3g.PC", "WN.T7.nQ.QV.7S.nb.Eg.Mf.PQ.RV.ZL.Ac.jK.Vx.4A.va.sg.qK.5x.u9.Y3.EG.Zz.wr.YJ.dJ.hV.HO.0K.RY.ob.JD.di.Ty.Iq.Nm.xR.pE.fw.DM.q6.JP.Fz.pn.ho.LV.HQ.Y2.3g.PC");
}

#[test]
fn hibkem1_auto_gen_test_245() {
   let k = 2;
   let max_levels = 100;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Mo", "Mo");
}

#[test]
fn hibkem1_auto_gen_test_246() {
   let k = 2;
   let max_levels = 100;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "9g.AU", "9g.AU");
}

#[test]
fn hibkem1_auto_gen_test_247() {
   let k = 2;
   let max_levels = 100;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Zo.WR.l4.qg.Wn.2H.AA.pD.4h.FV.G2.ct.T4.qj.yY.tv.LK.LK.RR.d9.3r.m1.Yj.Bw.9w", "Zo.WR.l4.qg.Wn.2H.AA.pD.4h.FV.G2.ct.T4.qj.yY.tv.LK.LK.RR.d9.3r.m1.Yj.Bw.9w");
}

#[test]
fn hibkem1_auto_gen_test_248() {
   let k = 2;
   let max_levels = 100;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "1n.yy.GN.BO.tI.uN.MP.lo.tv.ek.uD.Bw.ii.4D.VT.r0.R1.rZ.C3.1M.18.0J.Ra.aP.1B.5w.MS.ZM.km.oz.6N.fa.8A.n9.ki.MS.FK.D5.b1.eF.Lx.or.dw.3D.2A.Z6.G6.fK.2I.9o", "1n.yy.GN.BO.tI.uN.MP.lo.tv.ek.uD.Bw.ii.4D.VT.r0.R1.rZ.C3.1M.18.0J.Ra.aP.1B.5w.MS.ZM.km.oz.6N.fa.8A.n9.ki.MS.FK.D5.b1.eF.Lx.or.dw.3D.2A.Z6.G6.fK.2I.9o");
}

#[test]
fn hibkem1_auto_gen_test_249() {
   let k = 2;
   let max_levels = 100;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "ZH.A7.RI.1T.Hh.VG.fq.mE.jl.Wr.QR.7Q.vA.pk.C7.RD.HT.p9.ti.5e.b6.19.qA.M4.aV.IL.A3.pj.zs.XE.od.RO.uf.eA.Zz.K1.3S.Ji.Yx.1C.DF.Cf.WV.Bw.2r.EB.JR.mV.mj.47.Iv.8k.TN.Hj.nj.RE.FK.rt.og.rm.FL.H8.Sv.IB.VW.ed.Jk.uX.9h.PY.ea.zC.0v.HK.aR", "ZH.A7.RI.1T.Hh.VG.fq.mE.jl.Wr.QR.7Q.vA.pk.C7.RD.HT.p9.ti.5e.b6.19.qA.M4.aV.IL.A3.pj.zs.XE.od.RO.uf.eA.Zz.K1.3S.Ji.Yx.1C.DF.Cf.WV.Bw.2r.EB.JR.mV.mj.47.Iv.8k.TN.Hj.nj.RE.FK.rt.og.rm.FL.H8.Sv.IB.VW.ed.Jk.uX.9h.PY.ea.zC.0v.HK.aR");
}

#[test]
fn hibkem1_auto_gen_test_250() {
   let k = 2;
   let max_levels = 100;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "x3.AW.oB.mO.3J.H4.Kq.Ik.UV.iu.8r.lf.6K.it.vP.DT.FY.Qr.Ad.RX.Or.5l.6M.20.9Y.76.2G.qI.gm.Nt.yt.Di.vf.iL.GR.mY.8J.qI.vx.1d.1M.hi.05.xb.oH.W9.pD.NJ.Sw.7v.sJ.NE.Z1.H0.Gn.FN.fL.0o.bw.aD.AM.Ve.1Q.Mz.uM.b8.Au.8m.rE.41.pW.oR.yn.mi.42.q4.fi.aU.z4.Lj.HQ.kE.Yp.RK.rn.W2.PL.Oi.1c.FG.Cb.96.Ld.GL.9W.dB.vZ.xB", "x3.AW.oB.mO.3J.H4.Kq.Ik.UV.iu.8r.lf.6K.it.vP.DT.FY.Qr.Ad.RX.Or.5l.6M.20.9Y.76.2G.qI.gm.Nt.yt.Di.vf.iL.GR.mY.8J.qI.vx.1d.1M.hi.05.xb.oH.W9.pD.NJ.Sw.7v.sJ.NE.Z1.H0.Gn.FN.fL.0o.bw.aD.AM.Ve.1Q.Mz.uM.b8.Au.8m.rE.41.pW.oR.yn.mi.42.q4.fi.aU.z4.Lj.HQ.kE.Yp.RK.rn.W2.PL.Oi.1c.FG.Cb.96.Ld.GL.9W.dB.vZ.xB");
}

#[test]
fn hibkem1_auto_gen_test_251() {
   let k = 2;
   let max_levels = 100;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "rw.U8.Uc.jK.zE.kQ.d6.ou.Jj.fV.Nz.Ma.me.XN.ZV.tS.9L.Fd.Ua.4v.Lk.gv.mp.cw.5E.LY.y6.e3.QK.86.Lr.TC.VD.OJ.bH.lG.65.iZ.9z.Bs.Ux.hM.SM.Gp.nY.5A.8A.7j.hh.k4.vB.Jb.RI.Wi.UR.Ce.qM.Je.xZ.XX.lO.cu.pE.9d.xb.ZY.Ud.mm.nx.pv.eS.dK.dz.bc.Nx.1o.zM.lu.zn.Nu.wK.CA.sM.A0.Ef.js.UK.L5.NI.OW.8M.bC.Je.3C.t7.A4.Ob.XH.lo", "rw.U8.Uc.jK.zE.kQ.d6.ou.Jj.fV.Nz.Ma.me.XN.ZV.tS.9L.Fd.Ua.4v.Lk.gv.mp.cw.5E.LY.y6.e3.QK.86.Lr.TC.VD.OJ.bH.lG.65.iZ.9z.Bs.Ux.hM.SM.Gp.nY.5A.8A.7j.hh.k4.vB.Jb.RI.Wi.UR.Ce.qM.Je.xZ.XX.lO.cu.pE.9d.xb.ZY.Ud.mm.nx.pv.eS.dK.dz.bc.Nx.1o.zM.lu.zn.Nu.wK.CA.sM.A0.Ef.js.UK.L5.NI.OW.8M.bC.Je.3C.t7.A4.Ob.XH.lo");
}

#[test]
fn hibkem1_auto_gen_test_252() {
   let k = 2;
   let max_levels = 100;
   let gamma = 128;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Jf.Wa.Sl.f5.7Y.NL.rF.7p.Ph.eL.tv.Pi.5l.Rf.ey.nO.ln.j1.Er.Ss.ol.AT.5I.qX.xY.hC.Wt.ZV.H6.39.JH.Uz.SG.Po.ug.0D.ki.lq.qF.p6.mI.px.79.ci.C5.KF.il.ms.Cr.PE.Bj.ha.92.pK.Fl.wJ.mg.VR.qW.82.1u.sW.dM.IF.Az.me.HT.A1.C5.ks.tu.AZ.mK.pv.9e.MV.ZN.N0.Ap.8Y.dS.HD.NP.wV.CG.q7.IA.IN.U3.sL.th.2o.PS.Le.PG.PK.qq.iN.IF.y8", "Jf.Wa.Sl.f5.7Y.NL.rF.7p.Ph.eL.tv.Pi.5l.Rf.ey.nO.ln.j1.Er.Ss.ol.AT.5I.qX.xY.hC.Wt.ZV.H6.39.JH.Uz.SG.Po.ug.0D.ki.lq.qF.p6.mI.px.79.ci.C5.KF.il.ms.Cr.PE.Bj.ha.92.pK.Fl.wJ.mg.VR.qW.82.1u.sW.dM.IF.Az.me.HT.A1.C5.ks.tu.AZ.mK.pv.9e.MV.ZN.N0.Ap.8Y.dS.HD.NP.wV.CG.q7.IA.IN.U3.sL.th.2o.PS.Le.PG.PK.qq.iN.IF.y8");
}

#[test]
fn hibkem1_auto_gen_test_253() {
   let k = 2;
   let max_levels = 1;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "f6", "f6");
}

#[test]
fn hibkem1_auto_gen_test_254() {
   let k = 2;
   let max_levels = 2;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "aQ", "aQ");
}

#[test]
fn hibkem1_auto_gen_test_255() {
   let k = 2;
   let max_levels = 2;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "qo.Et", "qo.Et");
}

#[test]
fn hibkem1_auto_gen_test_256() {
   let k = 2;
   let max_levels = 4;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "82", "82");
}

#[test]
fn hibkem1_auto_gen_test_257() {
   let k = 2;
   let max_levels = 4;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "cX.Px", "cX.Px");
}

#[test]
fn hibkem1_auto_gen_test_258() {
   let k = 2;
   let max_levels = 4;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "lh.CP.cR", "lh.CP.cR");
}

#[test]
fn hibkem1_auto_gen_test_259() {
   let k = 2;
   let max_levels = 4;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Rw.0y.QN.YM", "Rw.0y.QN.YM");
}

#[test]
fn hibkem1_auto_gen_test_260() {
   let k = 2;
   let max_levels = 8;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Sn", "Sn");
}

#[test]
fn hibkem1_auto_gen_test_261() {
   let k = 2;
   let max_levels = 8;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "xT.hd", "xT.hd");
}

#[test]
fn hibkem1_auto_gen_test_262() {
   let k = 2;
   let max_levels = 8;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "sj.Ek.pj.C2", "sj.Ek.pj.C2");
}

#[test]
fn hibkem1_auto_gen_test_263() {
   let k = 2;
   let max_levels = 8;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "AV.zH.zr.J4.9S.ol", "AV.zH.zr.J4.9S.ol");
}

#[test]
fn hibkem1_auto_gen_test_264() {
   let k = 2;
   let max_levels = 8;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "8L.Gq.ZX.1L.sm.Fl.8V", "8L.Gq.ZX.1L.sm.Fl.8V");
}

#[test]
fn hibkem1_auto_gen_test_265() {
   let k = 2;
   let max_levels = 8;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "q1.71.MO.Ww.ER.BQ.G6.vE", "q1.71.MO.Ww.ER.BQ.G6.vE");
}

#[test]
fn hibkem1_auto_gen_test_266() {
   let k = 2;
   let max_levels = 10;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "OH", "OH");
}

#[test]
fn hibkem1_auto_gen_test_267() {
   let k = 2;
   let max_levels = 10;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "q8.7i", "q8.7i");
}

#[test]
fn hibkem1_auto_gen_test_268() {
   let k = 2;
   let max_levels = 10;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "ph.ex.ek.OG.W1", "ph.ex.ek.OG.W1");
}

#[test]
fn hibkem1_auto_gen_test_269() {
   let k = 2;
   let max_levels = 10;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "EY.qV.9t.IV.Bq.Ao.Rb", "EY.qV.9t.IV.Bq.Ao.Rb");
}

#[test]
fn hibkem1_auto_gen_test_270() {
   let k = 2;
   let max_levels = 10;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "ba.wn.r0.ML.Oq.Sq.cK.GD", "ba.wn.r0.ML.Oq.Sq.cK.GD");
}

#[test]
fn hibkem1_auto_gen_test_271() {
   let k = 2;
   let max_levels = 10;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Os.3V.jx.hQ.o8.sR.Jd.yT.PZ", "Os.3V.jx.hQ.o8.sR.Jd.yT.PZ");
}

#[test]
fn hibkem1_auto_gen_test_272() {
   let k = 2;
   let max_levels = 10;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "UV.R3.lu.2x.hm.o3.u8.X9.Qf.qz", "UV.R3.lu.2x.hm.o3.u8.X9.Qf.qz");
}

#[test]
fn hibkem1_auto_gen_test_273() {
   let k = 2;
   let max_levels = 50;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "2F", "2F");
}

#[test]
fn hibkem1_auto_gen_test_274() {
   let k = 2;
   let max_levels = 50;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Nd.YS", "Nd.YS");
}

#[test]
fn hibkem1_auto_gen_test_275() {
   let k = 2;
   let max_levels = 50;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "JK.0a.BL.Aw.gv.hA.Fg.SB.vn.Qq.YI.Sd", "JK.0a.BL.Aw.gv.hA.Fg.SB.vn.Qq.YI.Sd");
}

#[test]
fn hibkem1_auto_gen_test_276() {
   let k = 2;
   let max_levels = 50;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "W1.tW.sE.zY.3B.Fi.B1.6H.d0.yi.Ne.np.hz.PJ.hC.wW.vd.jf.Dn.X2.XQ.9w.1i.sB.S3", "W1.tW.sE.zY.3B.Fi.B1.6H.d0.yi.Ne.np.hz.PJ.hC.wW.vd.jf.Dn.X2.XQ.9w.1i.sB.S3");
}

#[test]
fn hibkem1_auto_gen_test_277() {
   let k = 2;
   let max_levels = 50;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "FY.p2.Qc.jN.xM.Mr.j3.xQ.0m.tz.RO.le.R8.wx.G7.JM.sj.d8.Nk.LC.8c.wD.CM.ri.51.8t.DA.yq.Vh.t6.8b.uD.pK.ke.Yf.be.EQ", "FY.p2.Qc.jN.xM.Mr.j3.xQ.0m.tz.RO.le.R8.wx.G7.JM.sj.d8.Nk.LC.8c.wD.CM.ri.51.8t.DA.yq.Vh.t6.8b.uD.pK.ke.Yf.be.EQ");
}

#[test]
fn hibkem1_auto_gen_test_278() {
   let k = 2;
   let max_levels = 50;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "EO.Sx.4s.u9.Wb.j1.jS.IG.oY.oG.AB.4H.5a.Sj.mK.PN.Rn.SY.dh.Iq.hs.o7.AJ.bv.u5.0I.zf.4n.hT.45.gY.th.A1.eK.iA.NZ.2B.WQ.nJ.X7.KH.x0.EI.3d.lr.Z7.VV.qw", "EO.Sx.4s.u9.Wb.j1.jS.IG.oY.oG.AB.4H.5a.Sj.mK.PN.Rn.SY.dh.Iq.hs.o7.AJ.bv.u5.0I.zf.4n.hT.45.gY.th.A1.eK.iA.NZ.2B.WQ.nJ.X7.KH.x0.EI.3d.lr.Z7.VV.qw");
}

#[test]
fn hibkem1_auto_gen_test_279() {
   let k = 2;
   let max_levels = 50;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "iZ.aC.BE.KH.uf.bz.Bb.96.gO.HC.wu.nc.WD.yq.0Y.fp.38.3S.uh.lP.fz.ui.Ti.cC.kA.Hm.1B.lK.R0.JL.VV.Fg.3i.kR.W0.3A.lb.QZ.3b.cY.ev.v7.dg.iW.ZO.US.2g.jx.YR", "iZ.aC.BE.KH.uf.bz.Bb.96.gO.HC.wu.nc.WD.yq.0Y.fp.38.3S.uh.lP.fz.ui.Ti.cC.kA.Hm.1B.lK.R0.JL.VV.Fg.3i.kR.W0.3A.lb.QZ.3b.cY.ev.v7.dg.iW.ZO.US.2g.jx.YR");
}

#[test]
fn hibkem1_auto_gen_test_280() {
   let k = 2;
   let max_levels = 50;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "DI.i5.fZ.II.VB.nu.O0.QG.43.Uw.eV.NL.24.9B.6a.Hk.Hz.A3.6q.No.t0.2l.0K.tY.Nv.IJ.Dd.9J.IS.Kh.0g.gR.3b.re.6V.U0.Sf.ak.Uv.yY.aq.ks.xC.4t.pz.lB.G5.Ca.5K.kK", "DI.i5.fZ.II.VB.nu.O0.QG.43.Uw.eV.NL.24.9B.6a.Hk.Hz.A3.6q.No.t0.2l.0K.tY.Nv.IJ.Dd.9J.IS.Kh.0g.gR.3b.re.6V.U0.Sf.ak.Uv.yY.aq.ks.xC.4t.pz.lB.G5.Ca.5K.kK");
}

#[test]
fn hibkem1_auto_gen_test_281() {
   let k = 2;
   let max_levels = 100;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "ee", "ee");
}

#[test]
fn hibkem1_auto_gen_test_282() {
   let k = 2;
   let max_levels = 100;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Gg.XA", "Gg.XA");
}

#[test]
fn hibkem1_auto_gen_test_283() {
   let k = 2;
   let max_levels = 100;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "DE.Z5.wQ.34.fp.5z.kX.tG.aE.sH.Yb.Ue.Ld.FT.m4.Lt.Uj.CA.b0.TP.be.CV.k1.or.xs", "DE.Z5.wQ.34.fp.5z.kX.tG.aE.sH.Yb.Ue.Ld.FT.m4.Lt.Uj.CA.b0.TP.be.CV.k1.or.xs");
}

#[test]
fn hibkem1_auto_gen_test_284() {
   let k = 2;
   let max_levels = 100;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "d4.Wb.93.XQ.ch.TZ.NA.us.dd.YH.b6.hJ.0U.Dv.Sc.DM.Uy.xi.yu.1Z.1Y.Lh.W5.pc.02.Kl.73.T5.SN.rQ.fR.BU.tE.0t.JP.jN.lK.jq.uP.Z5.vG.AW.Hy.Nv.2T.xO.5f.qb.uw.Py", "d4.Wb.93.XQ.ch.TZ.NA.us.dd.YH.b6.hJ.0U.Dv.Sc.DM.Uy.xi.yu.1Z.1Y.Lh.W5.pc.02.Kl.73.T5.SN.rQ.fR.BU.tE.0t.JP.jN.lK.jq.uP.Z5.vG.AW.Hy.Nv.2T.xO.5f.qb.uw.Py");
}

#[test]
fn hibkem1_auto_gen_test_285() {
   let k = 2;
   let max_levels = 100;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "wG.Oc.P8.OG.FF.1s.n4.J6.24.TH.ho.iE.oe.iG.XQ.ix.Wr.2D.E7.dn.yI.VZ.gx.2A.SC.Fj.hQ.oS.nl.We.7I.rg.zH.wd.gi.2Z.wq.RA.F8.8s.Iw.uM.Kg.Pm.PW.HI.Fj.dz.sE.xK.Bc.GA.dz.Cc.Kz.x9.74.aQ.s4.t6.gX.Fp.1W.Hw.36.u6.CU.17.m9.Og.si.V5.Es.2J.Vr", "wG.Oc.P8.OG.FF.1s.n4.J6.24.TH.ho.iE.oe.iG.XQ.ix.Wr.2D.E7.dn.yI.VZ.gx.2A.SC.Fj.hQ.oS.nl.We.7I.rg.zH.wd.gi.2Z.wq.RA.F8.8s.Iw.uM.Kg.Pm.PW.HI.Fj.dz.sE.xK.Bc.GA.dz.Cc.Kz.x9.74.aQ.s4.t6.gX.Fp.1W.Hw.36.u6.CU.17.m9.Og.si.V5.Es.2J.Vr");
}

#[test]
fn hibkem1_auto_gen_test_286() {
   let k = 2;
   let max_levels = 100;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "ed.hs.Ua.xF.fQ.YX.Ul.5V.9e.xv.aH.Vd.7D.FD.4T.Fy.2W.my.9p.W8.4C.So.Mm.w5.I3.vl.PV.mG.N4.I3.sj.Qv.9f.MM.4T.JS.7f.8D.ZD.Mm.Eg.Vr.aa.ZH.sO.bd.Cd.bK.2v.wX.7x.Xy.e3.1j.rs.Ms.MZ.oP.L0.iF.OD.d3.qW.zC.t0.dF.l5.h5.kB.IA.c0.5f.WC.cf.hO.on.QC.1N.xZ.Ag.Cx.Ur.TQ.sO.Iy.nx.qL.53.TD.SL.fx.6W.uM.rM.DU.sZ.UG.1n", "ed.hs.Ua.xF.fQ.YX.Ul.5V.9e.xv.aH.Vd.7D.FD.4T.Fy.2W.my.9p.W8.4C.So.Mm.w5.I3.vl.PV.mG.N4.I3.sj.Qv.9f.MM.4T.JS.7f.8D.ZD.Mm.Eg.Vr.aa.ZH.sO.bd.Cd.bK.2v.wX.7x.Xy.e3.1j.rs.Ms.MZ.oP.L0.iF.OD.d3.qW.zC.t0.dF.l5.h5.kB.IA.c0.5f.WC.cf.hO.on.QC.1N.xZ.Ag.Cx.Ur.TQ.sO.Iy.nx.qL.53.TD.SL.fx.6W.uM.rM.DU.sZ.UG.1n");
}

#[test]
fn hibkem1_auto_gen_test_287() {
   let k = 2;
   let max_levels = 100;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "Qj.ut.Wg.AP.UB.WX.rk.ym.E6.u3.Gi.n6.zG.Ro.XI.Xb.1Y.Hk.NA.ZS.wo.qm.aq.po.7S.J3.lC.1a.tI.mK.2J.af.FR.o0.Zj.LB.H3.Q6.vj.Dw.NG.p2.co.PP.Qi.7j.YF.Wi.a6.Yz.lY.8o.8I.i9.PN.SC.ti.l3.qa.Py.r7.KY.13.aH.I8.1G.me.ux.Ry.BD.d1.vO.vl.PR.GZ.OW.vn.Kl.UZ.qU.6T.mw.RP.7f.Q4.0d.f1.0p.ss.d6.eB.6A.Li.pz.aO.6o.IB.bN.zH", "Qj.ut.Wg.AP.UB.WX.rk.ym.E6.u3.Gi.n6.zG.Ro.XI.Xb.1Y.Hk.NA.ZS.wo.qm.aq.po.7S.J3.lC.1a.tI.mK.2J.af.FR.o0.Zj.LB.H3.Q6.vj.Dw.NG.p2.co.PP.Qi.7j.YF.Wi.a6.Yz.lY.8o.8I.i9.PN.SC.ti.l3.qa.Py.r7.KY.13.aH.I8.1G.me.ux.Ry.BD.d1.vO.vl.PR.GZ.OW.vn.Kl.UZ.qU.6T.mw.RP.7f.Q4.0d.f1.0p.ss.d6.eB.6A.Li.pz.aO.6o.IB.bN.zH");
}

#[test]
fn hibkem1_auto_gen_test_288() {
   let k = 2;
   let max_levels = 100;
   let gamma = 256;
   let scheme = HIBKEM1::new(k, max_levels, gamma);
   test_hibe_decrypt_ok(scheme, "rQ.j5.rs.2Z.DE.qI.2F.z6.kz.dN.bX.jw.Zf.Ki.rL.JQ.2E.hR.YT.hx.j2.YZ.Tt.QF.s9.Ur.jG.zh.3g.Ym.BB.mY.4k.wv.nD.zH.8b.if.Ti.yt.MK.0y.y9.Mh.M5.i9.tu.XB.Ta.Ui.ny.1H.oX.i3.ZJ.RY.xH.2X.cb.2a.2q.ek.j1.KO.UK.E9.wv.yG.wD.YS.na.qw.pw.kL.9L.0P.LH.Q7.b7.rx.bR.Ep.1g.1u.AH.SM.Oa.h3.YO.w6.tJ.9L.Mm.Kp.to.x4.JH.n9.pR.3Z", "rQ.j5.rs.2Z.DE.qI.2F.z6.kz.dN.bX.jw.Zf.Ki.rL.JQ.2E.hR.YT.hx.j2.YZ.Tt.QF.s9.Ur.jG.zh.3g.Ym.BB.mY.4k.wv.nD.zH.8b.if.Ti.yt.MK.0y.y9.Mh.M5.i9.tu.XB.Ta.Ui.ny.1H.oX.i3.ZJ.RY.xH.2X.cb.2a.2q.ek.j1.KO.UK.E9.wv.yG.wD.YS.na.qw.pw.kL.9L.0P.LH.Q7.b7.rx.bR.Ep.1g.1u.AH.SM.Oa.h3.YO.w6.tJ.9L.Mm.Kp.to.x4.JH.n9.pR.3Z");
}

#[test]
fn hibkem1_auto_gen_test_289() {
    let k = 1;
    let max_levels = 2;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "gS",
         "gS",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_290() {
    let k = 1;
    let max_levels = 4;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "8I",
         "8I",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_291() {
    let k = 1;
    let max_levels = 4;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "nx.dF",
         "nx.dF",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_292() {
    let k = 1;
    let max_levels = 4;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "na.dG.j4",
         "na.dG.j4",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_293() {
    let k = 1;
    let max_levels = 8;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "EX",
         "EX",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_294() {
    let k = 1;
    let max_levels = 8;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "fT.tp",
         "fT.tp",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_295() {
    let k = 1;
    let max_levels = 8;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "o8.Y5.0t.a8",
         "o8.Y5.0t.a8",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_296() {
    let k = 1;
    let max_levels = 8;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Xe.QJ.lv.zR.ib.dc",
         "Xe.QJ.lv.zR.ib.dc",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_297() {
    let k = 1;
    let max_levels = 8;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "6C.kp.5U.ed.7f.It.7G",
         "6C.kp.5U.ed.7f.It.7G",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_298() {
    let k = 1;
    let max_levels = 10;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "R8",
         "R8",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_299() {
    let k = 1;
    let max_levels = 10;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Ht.gQ",
         "Ht.gQ",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_300() {
    let k = 1;
    let max_levels = 10;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "xk.cY.Iv.bd.Vx",
         "xk.cY.Iv.bd.Vx",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_301() {
    let k = 1;
    let max_levels = 10;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "9H.SJ.Jc.bY.tv.8M.G6",
         "9H.SJ.Jc.bY.tv.8M.G6",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_302() {
    let k = 1;
    let max_levels = 10;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "KE.jH.gW.eJ.EN.0h.tp.29",
         "KE.jH.gW.eJ.EN.0h.tp.29",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_303() {
    let k = 1;
    let max_levels = 10;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "BF.xs.Yt.7Y.5G.jA.qG.tB.R0",
         "BF.xs.Yt.7Y.5G.jA.qG.tB.R0",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_304() {
    let k = 1;
    let max_levels = 50;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "7z",
         "7z",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_305() {
    let k = 1;
    let max_levels = 50;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "m9.Eq",
         "m9.Eq",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_306() {
    let k = 1;
    let max_levels = 50;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "t4.Zt.tk.RR.mc.vW.Pz.An.C9.IV.PW.FY",
         "t4.Zt.tk.RR.mc.vW.Pz.An.C9.IV.PW.FY",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_307() {
    let k = 1;
    let max_levels = 50;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "rZ.Hc.Ar.N8.WJ.Or.yo.3H.L4.X4.yp.AH.vw.D6.PB.uR.Z5.ND.fw.MD.nk.GS.Bh.pE.aO",
         "rZ.Hc.Ar.N8.WJ.Or.yo.3H.L4.X4.yp.AH.vw.D6.PB.uR.Z5.ND.fw.MD.nk.GS.Bh.pE.aO",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_308() {
    let k = 1;
    let max_levels = 50;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "tj.TM.0L.mY.rt.Nq.CV.nc.Ai.X9.nE.Kg.n2.RV.eG.0W.3k.3F.BA.kb.Qv.H6.Ws.w9.5h.ux.hr.Cb.it.CS.dF.WW.B8.7r.C0.SM.dc",
         "tj.TM.0L.mY.rt.Nq.CV.nc.Ai.X9.nE.Kg.n2.RV.eG.0W.3k.3F.BA.kb.Qv.H6.Ws.w9.5h.ux.hr.Cb.it.CS.dF.WW.B8.7r.C0.SM.dc",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_309() {
    let k = 1;
    let max_levels = 50;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "av.ki.aX.SL.KO.xB.Ex.8y.mW.Cg.HW.s1.O8.pF.xM.e4.yN.Rn.AD.Uj.Cq.5n.9k.TA.cA.el.d6.RT.o9.26.Rd.yY.us.IH.1R.sy.X1.8W.6O.Vn.dM.bs.EB.Y5.L4.xl.kg.Z7",
         "av.ki.aX.SL.KO.xB.Ex.8y.mW.Cg.HW.s1.O8.pF.xM.e4.yN.Rn.AD.Uj.Cq.5n.9k.TA.cA.el.d6.RT.o9.26.Rd.yY.us.IH.1R.sy.X1.8W.6O.Vn.dM.bs.EB.Y5.L4.xl.kg.Z7",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_310() {
    let k = 1;
    let max_levels = 50;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "GI.o7.9q.Vs.Ap.38.lW.mC.Li.0v.cD.F5.gp.B3.oU.vZ.xr.HZ.qU.wd.XC.zH.Eh.X8.QI.kC.Om.TB.gy.AB.qd.ju.0e.oJ.lp.Un.NE.d9.pw.Tl.JL.df.pL.r2.Bk.av.Gu.sd.Cz",
         "GI.o7.9q.Vs.Ap.38.lW.mC.Li.0v.cD.F5.gp.B3.oU.vZ.xr.HZ.qU.wd.XC.zH.Eh.X8.QI.kC.Om.TB.gy.AB.qd.ju.0e.oJ.lp.Un.NE.d9.pw.Tl.JL.df.pL.r2.Bk.av.Gu.sd.Cz",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_311() {
    let k = 1;
    let max_levels = 100;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "ww",
         "ww",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_312() {
    let k = 1;
    let max_levels = 100;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "kw.fx",
         "kw.fx",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_313() {
    let k = 1;
    let max_levels = 100;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "tZ.2p.NA.wu.6H.kE.80.xR.HV.OV.uF.Vg.jU.ov.n0.gE.Yg.ll.uV.TW.0G.Rj.hl.K5.pE",
         "tZ.2p.NA.wu.6H.kE.80.xR.HV.OV.uF.Vg.jU.ov.n0.gE.Yg.ll.uV.TW.0G.Rj.hl.K5.pE",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_314() {
    let k = 1;
    let max_levels = 100;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "9w.Nj.GY.ya.w9.xg.pm.Xk.qh.N5.XS.fD.pf.ND.Qo.LF.eX.r5.Lm.pS.1l.RU.Qk.n3.Wg.2j.5s.b2.rq.1S.lT.xa.hR.6p.Gw.or.c2.JJ.sO.ml.x8.eh.Ii.YA.ZJ.W7.e3.dg.aM.rF",
         "9w.Nj.GY.ya.w9.xg.pm.Xk.qh.N5.XS.fD.pf.ND.Qo.LF.eX.r5.Lm.pS.1l.RU.Qk.n3.Wg.2j.5s.b2.rq.1S.lT.xa.hR.6p.Gw.or.c2.JJ.sO.ml.x8.eh.Ii.YA.ZJ.W7.e3.dg.aM.rF",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_315() {
    let k = 1;
    let max_levels = 100;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "H8.7B.j4.eZ.tY.ea.uQ.Z8.qd.s2.EY.P3.um.St.L4.aC.Lw.g2.18.oD.W1.Gq.qS.pf.Ta.vz.d2.yQ.rC.Oe.dA.8X.7C.SG.6v.ql.XN.ML.4h.Ta.R8.ud.EW.0c.IG.SB.yI.Op.sw.fX.F2.gA.ap.LX.kn.ZC.RS.SU.oS.ZZ.8J.Cq.21.cv.6T.g2.Rd.aK.7N.QS.0o.BZ.fg.nU.Q5",
         "H8.7B.j4.eZ.tY.ea.uQ.Z8.qd.s2.EY.P3.um.St.L4.aC.Lw.g2.18.oD.W1.Gq.qS.pf.Ta.vz.d2.yQ.rC.Oe.dA.8X.7C.SG.6v.ql.XN.ML.4h.Ta.R8.ud.EW.0c.IG.SB.yI.Op.sw.fX.F2.gA.ap.LX.kn.ZC.RS.SU.oS.ZZ.8J.Cq.21.cv.6T.g2.Rd.aK.7N.QS.0o.BZ.fg.nU.Q5",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_316() {
    let k = 1;
    let max_levels = 100;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Eh.Nf.nE.9d.eV.00.am.9x.Iw.6N.Zz.KR.m4.TL.md.Ud.NE.Jl.ow.Kf.wZ.ao.4m.7h.0J.ZR.hq.KS.JE.eg.9I.dK.gY.3A.Ob.vu.oo.c8.rX.z0.R7.vS.jx.do.di.K2.bJ.IY.Nq.v4.5p.7b.W9.x0.Yo.4o.ge.Hu.Cy.YF.q3.TN.TY.gV.lO.pG.uV.Ou.nb.wu.pE.4A.ok.sj.xU.km.QV.tC.ZD.u8.G9.d4.1g.sL.Iy.yn.gM.gJ.8s.kW.y3.kR.5A.Yc.GG.oA.7j.cb",
         "Eh.Nf.nE.9d.eV.00.am.9x.Iw.6N.Zz.KR.m4.TL.md.Ud.NE.Jl.ow.Kf.wZ.ao.4m.7h.0J.ZR.hq.KS.JE.eg.9I.dK.gY.3A.Ob.vu.oo.c8.rX.z0.R7.vS.jx.do.di.K2.bJ.IY.Nq.v4.5p.7b.W9.x0.Yo.4o.ge.Hu.Cy.YF.q3.TN.TY.gV.lO.pG.uV.Ou.nb.wu.pE.4A.ok.sj.xU.km.QV.tC.ZD.u8.G9.d4.1g.sL.Iy.yn.gM.gJ.8s.kW.y3.kR.5A.Yc.GG.oA.7j.cb",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_317() {
    let k = 1;
    let max_levels = 100;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "hM.qD.1e.Gl.hl.H0.os.yA.03.nm.Gm.Qs.VD.wv.Gs.z4.hb.oQ.1w.R0.TL.c2.sg.5C.4R.G3.lc.ZG.dF.2W.FY.Af.o9.X6.Xa.gs.32.tv.tz.gE.B2.LR.1y.P2.kN.Gk.Ff.Vt.k6.ZZ.M9.0s.39.Co.nq.yL.P5.KL.jT.R9.cs.Uv.pw.ki.vm.U0.4e.KH.9r.Qb.e5.sy.IP.ib.8i.5f.qp.pH.e3.Fs.Ep.4l.oN.0j.M7.n1.YA.J9.mR.bP.Ph.FY.iL.z8.5U.6T.em.eb.Ll",
         "hM.qD.1e.Gl.hl.H0.os.yA.03.nm.Gm.Qs.VD.wv.Gs.z4.hb.oQ.1w.R0.TL.c2.sg.5C.4R.G3.lc.ZG.dF.2W.FY.Af.o9.X6.Xa.gs.32.tv.tz.gE.B2.LR.1y.P2.kN.Gk.Ff.Vt.k6.ZZ.M9.0s.39.Co.nq.yL.P5.KL.jT.R9.cs.Uv.pw.ki.vm.U0.4e.KH.9r.Qb.e5.sy.IP.ib.8i.5f.qp.pH.e3.Fs.Ep.4l.oN.0j.M7.n1.YA.J9.mR.bP.Ph.FY.iL.z8.5U.6T.em.eb.Ll",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_318() {
    let k = 1;
    let max_levels = 2;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "eB",
         "eB",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_319() {
    let k = 1;
    let max_levels = 4;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "3S",
         "3S",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_320() {
    let k = 1;
    let max_levels = 4;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "vL.BB",
         "vL.BB",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_321() {
    let k = 1;
    let max_levels = 4;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Bd.TE.zD",
         "Bd.TE.zD",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_322() {
    let k = 1;
    let max_levels = 8;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "vd",
         "vd",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_323() {
    let k = 1;
    let max_levels = 8;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "xh.hA",
         "xh.hA",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_324() {
    let k = 1;
    let max_levels = 8;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Ku.6b.bA.0U",
         "Ku.6b.bA.0U",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_325() {
    let k = 1;
    let max_levels = 8;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "QZ.HT.1h.wB.Tc.97",
         "QZ.HT.1h.wB.Tc.97",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_326() {
    let k = 1;
    let max_levels = 8;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "4y.75.TX.rK.Sr.ch.XJ",
         "4y.75.TX.rK.Sr.ch.XJ",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_327() {
    let k = 1;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "MJ",
         "MJ",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_328() {
    let k = 1;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "KC.gm",
         "KC.gm",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_329() {
    let k = 1;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "y4.xT.ae.8C.B4",
         "y4.xT.ae.8C.B4",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_330() {
    let k = 1;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Pe.fm.ZJ.cJ.Ls.bb.nk",
         "Pe.fm.ZJ.cJ.Ls.bb.nk",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_331() {
    let k = 1;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "TA.cI.TM.3z.Ax.9I.gm.sM",
         "TA.cI.TM.3z.Ax.9I.gm.sM",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_332() {
    let k = 1;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "jZ.zO.jk.47.Fw.YY.wf.Oq.mE",
         "jZ.zO.jk.47.Fw.YY.wf.Oq.mE",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_333() {
    let k = 1;
    let max_levels = 50;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "SR",
         "SR",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_334() {
    let k = 1;
    let max_levels = 50;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "L2.D7",
         "L2.D7",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_335() {
    let k = 1;
    let max_levels = 50;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "kG.8s.wA.Qk.oo.Vt.u2.5B.nC.fR.Tj.4A",
         "kG.8s.wA.Qk.oo.Vt.u2.5B.nC.fR.Tj.4A",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_336() {
    let k = 1;
    let max_levels = 50;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "k3.mP.Ul.jl.DD.s7.F7.yi.5u.X4.ND.As.xS.Ye.9F.bW.xU.7p.5C.wG.HE.6l.1n.EM.i1",
         "k3.mP.Ul.jl.DD.s7.F7.yi.5u.X4.ND.As.xS.Ye.9F.bW.xU.7p.5C.wG.HE.6l.1n.EM.i1",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_337() {
    let k = 1;
    let max_levels = 50;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "zc.vo.ey.kd.oS.MA.Pn.ir.Dl.kt.Ib.VR.RC.bt.ti.Iu.R1.li.Fp.uR.ci.fQ.0n.FC.7P.tJ.jY.zP.uj.Z1.jy.g0.tO.Sc.AF.4s.8H",
         "zc.vo.ey.kd.oS.MA.Pn.ir.Dl.kt.Ib.VR.RC.bt.ti.Iu.R1.li.Fp.uR.ci.fQ.0n.FC.7P.tJ.jY.zP.uj.Z1.jy.g0.tO.Sc.AF.4s.8H",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_338() {
    let k = 1;
    let max_levels = 50;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "yu.a0.Os.5H.Rn.Os.Jb.5P.7z.eb.GY.J9.Hc.ei.HT.nV.jY.89.cz.Fw.aL.z4.Hd.Yi.PE.je.vi.HG.EP.aL.me.ri.Cx.7B.tn.BN.Ct.Vv.gP.AZ.37.X1.R1.i9.6c.00.vx.WG",
         "yu.a0.Os.5H.Rn.Os.Jb.5P.7z.eb.GY.J9.Hc.ei.HT.nV.jY.89.cz.Fw.aL.z4.Hd.Yi.PE.je.vi.HG.EP.aL.me.ri.Cx.7B.tn.BN.Ct.Vv.gP.AZ.37.X1.R1.i9.6c.00.vx.WG",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_339() {
    let k = 1;
    let max_levels = 50;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "ZT.5H.il.vx.We.U4.pY.Wl.GW.io.0C.MI.Vc.9u.yj.39.9C.HP.xh.MC.xL.Yy.2L.Rs.aj.TZ.Ld.x9.wj.OR.Az.z6.Ga.rU.Ir.2n.cH.gy.5a.lf.eC.dQ.NF.9P.Cn.7T.YW.Sc.Jt",
         "ZT.5H.il.vx.We.U4.pY.Wl.GW.io.0C.MI.Vc.9u.yj.39.9C.HP.xh.MC.xL.Yy.2L.Rs.aj.TZ.Ld.x9.wj.OR.Az.z6.Ga.rU.Ir.2n.cH.gy.5a.lf.eC.dQ.NF.9P.Cn.7T.YW.Sc.Jt",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_340() {
    let k = 1;
    let max_levels = 100;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "h2",
         "h2",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_341() {
    let k = 1;
    let max_levels = 100;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Vt.y3",
         "Vt.y3",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_342() {
    let k = 1;
    let max_levels = 100;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "At.JJ.Q2.La.LD.rQ.ZC.vp.II.9y.vb.gi.dl.9r.kL.Dr.6G.di.sT.1z.cM.AA.Kw.ma.WJ",
         "At.JJ.Q2.La.LD.rQ.ZC.vp.II.9y.vb.gi.dl.9r.kL.Dr.6G.di.sT.1z.cM.AA.Kw.ma.WJ",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_343() {
    let k = 1;
    let max_levels = 100;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "fy.ka.8H.62.au.Tl.A1.Uu.w9.kF.GT.8i.kF.zT.qE.u3.9m.S9.iD.IP.ze.bd.UI.Qg.pK.Rm.u9.pU.p9.mH.lr.8r.QA.Jv.jr.qJ.rX.qC.w0.Gn.hw.DI.qz.EA.at.c0.Mn.zf.2C.uc",
         "fy.ka.8H.62.au.Tl.A1.Uu.w9.kF.GT.8i.kF.zT.qE.u3.9m.S9.iD.IP.ze.bd.UI.Qg.pK.Rm.u9.pU.p9.mH.lr.8r.QA.Jv.jr.qJ.rX.qC.w0.Gn.hw.DI.qz.EA.at.c0.Mn.zf.2C.uc",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_344() {
    let k = 1;
    let max_levels = 100;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Lz.uU.Xo.sE.P1.ua.kd.qU.Fw.Db.MO.w0.Qn.ej.OP.UF.vl.aD.zW.1l.At.cs.i8.R0.ke.hi.l6.zV.BL.FH.b9.aB.8f.qT.oJ.lo.aN.Qg.H8.6C.W0.rP.TB.wd.Mt.x8.MS.6p.QS.J4.Eo.Z8.Y5.r7.XJ.XM.s2.PS.NW.cL.tr.Ud.rt.4m.wW.GD.PU.AO.xc.tV.WK.uB.gI.kf.V9",
         "Lz.uU.Xo.sE.P1.ua.kd.qU.Fw.Db.MO.w0.Qn.ej.OP.UF.vl.aD.zW.1l.At.cs.i8.R0.ke.hi.l6.zV.BL.FH.b9.aB.8f.qT.oJ.lo.aN.Qg.H8.6C.W0.rP.TB.wd.Mt.x8.MS.6p.QS.J4.Eo.Z8.Y5.r7.XJ.XM.s2.PS.NW.cL.tr.Ud.rt.4m.wW.GD.PU.AO.xc.tV.WK.uB.gI.kf.V9",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_345() {
    let k = 1;
    let max_levels = 100;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Hv.wU.by.rq.Vw.Mg.ef.us.Br.n3.nM.RA.h5.zT.5w.I1.CK.tK.gR.ci.xv.f0.K7.1p.FF.0d.fg.oS.fY.VM.sR.E5.KA.4n.0K.Mm.In.gz.tW.5A.mx.yV.ix.Tb.KD.hQ.7m.l5.Ug.GP.Th.1j.Si.Bq.N0.DG.0G.CI.kD.21.7m.W6.0o.np.YO.yu.Qs.8U.ff.2e.Ya.uV.DC.dw.96.JV.am.kg.gQ.Iu.DX.Z3.9i.vv.Wd.NJ.XJ.T8.V8.jp.1J.RC.da.G0.iN.sN.DZ.xH",
         "Hv.wU.by.rq.Vw.Mg.ef.us.Br.n3.nM.RA.h5.zT.5w.I1.CK.tK.gR.ci.xv.f0.K7.1p.FF.0d.fg.oS.fY.VM.sR.E5.KA.4n.0K.Mm.In.gz.tW.5A.mx.yV.ix.Tb.KD.hQ.7m.l5.Ug.GP.Th.1j.Si.Bq.N0.DG.0G.CI.kD.21.7m.W6.0o.np.YO.yu.Qs.8U.ff.2e.Ya.uV.DC.dw.96.JV.am.kg.gQ.Iu.DX.Z3.9i.vv.Wd.NJ.XJ.T8.V8.jp.1J.RC.da.G0.iN.sN.DZ.xH",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_346() {
    let k = 1;
    let max_levels = 100;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "BP.C9.Ij.Tx.8Z.sf.Cl.bc.Wg.Jm.TO.kn.ja.TY.aV.XK.rm.vI.Er.PM.wk.VA.lQ.V3.2u.ya.E5.8X.IU.Tu.nB.t1.1w.Ac.6r.no.Ia.i5.QT.V7.Yn.L4.aJ.4z.g4.fR.sG.iY.vt.ui.Iq.UJ.8I.8H.Lr.rm.Ha.Ar.7J.Qr.Qn.WD.B5.xj.Mr.Wk.Ka.3n.Zl.Z0.QT.kH.7w.ys.qm.1I.ug.TD.Dr.EJ.Uy.kH.lL.rs.Su.wD.Dr.8k.W4.8B.aM.Od.tl.xL.fs.Rk.jX.Jk.qJ",
         "BP.C9.Ij.Tx.8Z.sf.Cl.bc.Wg.Jm.TO.kn.ja.TY.aV.XK.rm.vI.Er.PM.wk.VA.lQ.V3.2u.ya.E5.8X.IU.Tu.nB.t1.1w.Ac.6r.no.Ia.i5.QT.V7.Yn.L4.aJ.4z.g4.fR.sG.iY.vt.ui.Iq.UJ.8I.8H.Lr.rm.Ha.Ar.7J.Qr.Qn.WD.B5.xj.Mr.Wk.Ka.3n.Zl.Z0.QT.kH.7w.ys.qm.1I.ug.TD.Dr.EJ.Uy.kH.lL.rs.Su.wD.Dr.8k.W4.8B.aM.Od.tl.xL.fs.Rk.jX.Jk.qJ",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_347() {
    let k = 1;
    let max_levels = 2;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "MZ",
         "MZ",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_348() {
    let k = 1;
    let max_levels = 4;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Yu",
         "Yu",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_349() {
    let k = 1;
    let max_levels = 4;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "BY.q4",
         "BY.q4",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_350() {
    let k = 1;
    let max_levels = 4;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "wc.Ve.WB",
         "wc.Ve.WB",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_351() {
    let k = 1;
    let max_levels = 8;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "ae",
         "ae",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_352() {
    let k = 1;
    let max_levels = 8;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "wm.gl",
         "wm.gl",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_353() {
    let k = 1;
    let max_levels = 8;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "6t.FE.Ik.tD",
         "6t.FE.Ik.tD",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_354() {
    let k = 1;
    let max_levels = 8;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Ai.6q.9j.AU.lP.XW",
         "Ai.6q.9j.AU.lP.XW",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_355() {
    let k = 1;
    let max_levels = 8;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "ip.Vo.Yl.Hz.lj.By.Zb",
         "ip.Vo.Yl.Hz.lj.By.Zb",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_356() {
    let k = 1;
    let max_levels = 10;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Qe",
         "Qe",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_357() {
    let k = 1;
    let max_levels = 10;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "VZ.kE",
         "VZ.kE",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_358() {
    let k = 1;
    let max_levels = 10;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "50.HZ.tm.E6.aU",
         "50.HZ.tm.E6.aU",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_359() {
    let k = 1;
    let max_levels = 10;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "5l.2c.Ui.qR.g6.0B.Kw",
         "5l.2c.Ui.qR.g6.0B.Kw",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_360() {
    let k = 1;
    let max_levels = 10;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "8e.oM.F1.1k.J0.bT.1R.9Z",
         "8e.oM.F1.1k.J0.bT.1R.9Z",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_361() {
    let k = 1;
    let max_levels = 10;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "fm.cD.hK.zo.bS.TJ.jB.OX.Tk",
         "fm.cD.hK.zo.bS.TJ.jB.OX.Tk",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_362() {
    let k = 1;
    let max_levels = 50;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "8e",
         "8e",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_363() {
    let k = 1;
    let max_levels = 50;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "WG.Pw",
         "WG.Pw",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_364() {
    let k = 1;
    let max_levels = 50;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Dx.rt.Nq.hj.XA.eO.Zx.r0.GW.uj.cF.Zk",
         "Dx.rt.Nq.hj.XA.eO.Zx.r0.GW.uj.cF.Zk",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_365() {
    let k = 1;
    let max_levels = 50;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Ck.R5.oI.4L.gB.oq.Os.6L.rw.9I.vS.Sl.eg.a8.kT.bz.tW.TD.NN.IV.Tx.df.Hs.2C.Dm",
         "Ck.R5.oI.4L.gB.oq.Os.6L.rw.9I.vS.Sl.eg.a8.kT.bz.tW.TD.NN.IV.Tx.df.Hs.2C.Dm",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_366() {
    let k = 1;
    let max_levels = 50;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "UP.dG.h9.S0.Wt.qH.i2.uj.3K.SY.ab.74.A0.bS.GB.XC.Gw.sW.cl.uH.D1.FJ.ix.3t.Wm.rW.Ta.2r.al.85.u6.du.tY.ms.qB.fU.gR",
         "UP.dG.h9.S0.Wt.qH.i2.uj.3K.SY.ab.74.A0.bS.GB.XC.Gw.sW.cl.uH.D1.FJ.ix.3t.Wm.rW.Ta.2r.al.85.u6.du.tY.ms.qB.fU.gR",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_367() {
    let k = 1;
    let max_levels = 50;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "kd.zh.6B.N1.Hm.Bh.Z8.yv.Zn.xn.99.Pu.gt.Af.kc.Io.fz.0W.27.zD.Rg.Zz.wG.Nh.6D.tV.Vx.U2.i4.WI.R9.1q.TQ.ph.LV.Oz.3a.kz.Sj.Dv.aS.Or.5Q.wu.UQ.Nk.Ed.NY",
         "kd.zh.6B.N1.Hm.Bh.Z8.yv.Zn.xn.99.Pu.gt.Af.kc.Io.fz.0W.27.zD.Rg.Zz.wG.Nh.6D.tV.Vx.U2.i4.WI.R9.1q.TQ.ph.LV.Oz.3a.kz.Sj.Dv.aS.Or.5Q.wu.UQ.Nk.Ed.NY",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_368() {
    let k = 1;
    let max_levels = 50;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "cZ.xg.2f.nx.QW.Bu.NJ.wp.PZ.sm.kB.J4.24.wX.4D.Bm.Os.Ht.Ep.Iz.Db.Qs.ra.dW.7q.Xm.cC.7D.eU.T5.nd.xX.Wt.UG.CA.O9.Ue.Hz.2e.9j.4l.z2.zr.in.uk.Pk.MJ.vT.X7",
         "cZ.xg.2f.nx.QW.Bu.NJ.wp.PZ.sm.kB.J4.24.wX.4D.Bm.Os.Ht.Ep.Iz.Db.Qs.ra.dW.7q.Xm.cC.7D.eU.T5.nd.xX.Wt.UG.CA.O9.Ue.Hz.2e.9j.4l.z2.zr.in.uk.Pk.MJ.vT.X7",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_369() {
    let k = 1;
    let max_levels = 100;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "9L",
         "9L",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_370() {
    let k = 1;
    let max_levels = 100;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Yd.eA",
         "Yd.eA",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_371() {
    let k = 1;
    let max_levels = 100;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "br.Ue.g2.qH.zp.PX.MK.8k.aC.8e.Ob.2J.5C.Om.2b.au.Z6.X8.1V.7h.Aa.bL.Jj.Mc.GQ",
         "br.Ue.g2.qH.zp.PX.MK.8k.aC.8e.Ob.2J.5C.Om.2b.au.Z6.X8.1V.7h.Aa.bL.Jj.Mc.GQ",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_372() {
    let k = 1;
    let max_levels = 100;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Bx.Jx.2e.Ys.fj.97.lc.xt.pD.qP.oX.bD.gY.gT.Dw.t9.v8.6Z.LR.f0.41.Vh.oI.B8.fF.hI.lz.mC.RE.zG.9t.gr.KP.FE.Ef.4I.cx.GS.Fn.sb.GV.aD.uI.lX.dR.ib.dd.XK.h1.PX",
         "Bx.Jx.2e.Ys.fj.97.lc.xt.pD.qP.oX.bD.gY.gT.Dw.t9.v8.6Z.LR.f0.41.Vh.oI.B8.fF.hI.lz.mC.RE.zG.9t.gr.KP.FE.Ef.4I.cx.GS.Fn.sb.GV.aD.uI.lX.dR.ib.dd.XK.h1.PX",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_373() {
    let k = 1;
    let max_levels = 100;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "0J.tz.Vg.xA.08.8u.0Z.li.y9.2V.PQ.qp.Ub.Oq.oR.1f.72.C6.qf.LD.0N.nS.tX.St.kR.rP.UH.Ox.wt.xp.vW.JY.bc.ZW.xS.cX.80.Sd.ON.CD.MK.y6.iP.CX.5j.so.W0.Qm.mt.dH.Dp.Ck.9A.l4.sV.8z.v0.jG.jS.G3.4o.xr.ar.jT.Ti.WK.sG.ZJ.he.By.i6.mu.pp.WW.7u",
         "0J.tz.Vg.xA.08.8u.0Z.li.y9.2V.PQ.qp.Ub.Oq.oR.1f.72.C6.qf.LD.0N.nS.tX.St.kR.rP.UH.Ox.wt.xp.vW.JY.bc.ZW.xS.cX.80.Sd.ON.CD.MK.y6.iP.CX.5j.so.W0.Qm.mt.dH.Dp.Ck.9A.l4.sV.8z.v0.jG.jS.G3.4o.xr.ar.jT.Ti.WK.sG.ZJ.he.By.i6.mu.pp.WW.7u",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_374() {
    let k = 1;
    let max_levels = 100;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "zO.lc.4t.67.3G.uq.eE.El.33.x1.We.i3.in.1z.Hq.pl.i5.AN.MA.If.jT.aB.PR.XH.fv.8d.wn.NL.Ol.gc.hZ.k8.Yu.aG.qV.kh.2R.rV.uP.Wx.zb.LM.uq.na.iz.WJ.h9.kr.dY.qM.MS.9z.hL.S9.ZR.x6.wQ.KH.EM.AG.9e.gI.6m.TK.gc.CF.GP.UH.kj.tI.p9.4c.PI.uY.1D.CQ.BV.c7.ji.rI.W9.af.dk.xA.56.4O.xP.ZT.28.YS.cs.mL.Rc.1N.dZ.h0.IT.xP",
         "zO.lc.4t.67.3G.uq.eE.El.33.x1.We.i3.in.1z.Hq.pl.i5.AN.MA.If.jT.aB.PR.XH.fv.8d.wn.NL.Ol.gc.hZ.k8.Yu.aG.qV.kh.2R.rV.uP.Wx.zb.LM.uq.na.iz.WJ.h9.kr.dY.qM.MS.9z.hL.S9.ZR.x6.wQ.KH.EM.AG.9e.gI.6m.TK.gc.CF.GP.UH.kj.tI.p9.4c.PI.uY.1D.CQ.BV.c7.ji.rI.W9.af.dk.xA.56.4O.xP.ZT.28.YS.cs.mL.Rc.1N.dZ.h0.IT.xP",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_375() {
    let k = 1;
    let max_levels = 100;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "j5.4N.Ex.oS.qD.RP.xU.Ft.Xe.9u.PB.S1.Xq.4f.g6.dG.xo.TO.aT.iv.cP.tA.Pa.tK.Y5.s5.Ui.T8.aK.rS.td.lL.CM.MP.KG.UZ.ei.Yd.YQ.Jf.bz.SY.Jh.Zp.9b.Ub.2U.vv.fI.13.J4.zV.aD.pr.O0.xg.Es.iM.Rw.97.57.Ts.vP.oR.iT.YD.ep.8j.XZ.lK.aK.BG.Gk.gC.8i.Ze.1w.Yo.fu.Cd.Z0.xl.PK.Nf.5V.jO.1b.Ss.5p.BL.EJ.CH.Yi.Rb.Uc.tY.Yb.n3.Gp",
         "j5.4N.Ex.oS.qD.RP.xU.Ft.Xe.9u.PB.S1.Xq.4f.g6.dG.xo.TO.aT.iv.cP.tA.Pa.tK.Y5.s5.Ui.T8.aK.rS.td.lL.CM.MP.KG.UZ.ei.Yd.YQ.Jf.bz.SY.Jh.Zp.9b.Ub.2U.vv.fI.13.J4.zV.aD.pr.O0.xg.Es.iM.Rw.97.57.Ts.vP.oR.iT.YD.ep.8j.XZ.lK.aK.BG.Gk.gC.8i.Ze.1w.Yo.fu.Cd.Z0.xl.PK.Nf.5V.jO.1b.Ss.5p.BL.EJ.CH.Yi.Rb.Uc.tY.Yb.n3.Gp",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_376() {
    let k = 1;
    let max_levels = 2;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "2z",
         "2z",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_377() {
    let k = 1;
    let max_levels = 4;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "04",
         "04",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_378() {
    let k = 1;
    let max_levels = 4;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Lc.cu",
         "Lc.cu",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_379() {
    let k = 1;
    let max_levels = 4;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "9A.hO.6i",
         "9A.hO.6i",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_380() {
    let k = 1;
    let max_levels = 8;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "8v",
         "8v",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_381() {
    let k = 1;
    let max_levels = 8;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "aC.CW",
         "aC.CW",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_382() {
    let k = 1;
    let max_levels = 8;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "KL.Xx.LO.Vd",
         "KL.Xx.LO.Vd",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_383() {
    let k = 1;
    let max_levels = 8;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "kr.VP.vC.JH.yG.IY",
         "kr.VP.vC.JH.yG.IY",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_384() {
    let k = 1;
    let max_levels = 8;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Hg.ie.4x.0h.u5.Lh.w6",
         "Hg.ie.4x.0h.u5.Lh.w6",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_385() {
    let k = 1;
    let max_levels = 10;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "xq",
         "xq",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_386() {
    let k = 1;
    let max_levels = 10;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "T5.ME",
         "T5.ME",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_387() {
    let k = 1;
    let max_levels = 10;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "yN.Km.2A.l2.Tx",
         "yN.Km.2A.l2.Tx",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_388() {
    let k = 1;
    let max_levels = 10;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "qR.EG.lT.VM.O1.Jx.jZ",
         "qR.EG.lT.VM.O1.Jx.jZ",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_389() {
    let k = 1;
    let max_levels = 10;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "JR.We.e7.6B.en.tb.VU.6x",
         "JR.We.e7.6B.en.tb.VU.6x",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_390() {
    let k = 1;
    let max_levels = 10;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "l7.5U.CQ.7Z.xY.Rf.pk.Tw.bp",
         "l7.5U.CQ.7Z.xY.Rf.pk.Tw.bp",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_391() {
    let k = 1;
    let max_levels = 50;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "mf",
         "mf",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_392() {
    let k = 1;
    let max_levels = 50;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Pm.aS",
         "Pm.aS",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_393() {
    let k = 1;
    let max_levels = 50;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Hv.Zi.cv.Sn.fW.3w.Ux.Kr.m2.oN.kQ.v0",
         "Hv.Zi.cv.Sn.fW.3w.Ux.Kr.m2.oN.kQ.v0",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_394() {
    let k = 1;
    let max_levels = 50;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "zF.wJ.GU.mN.Jk.om.Cr.vp.nB.j2.C6.HP.at.SW.qF.eu.Hb.Cw.Ye.6C.Cj.F3.I0.IH.P9",
         "zF.wJ.GU.mN.Jk.om.Cr.vp.nB.j2.C6.HP.at.SW.qF.eu.Hb.Cw.Ye.6C.Cj.F3.I0.IH.P9",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_395() {
    let k = 1;
    let max_levels = 50;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "EM.SB.lu.bO.Op.6u.3f.mU.kf.Fg.TG.eq.TQ.vU.oL.0a.50.XS.HL.lF.hx.lp.US.lq.GN.Ft.Ez.rQ.BE.Ek.Fr.zx.Vj.I8.wX.8W.0f",
         "EM.SB.lu.bO.Op.6u.3f.mU.kf.Fg.TG.eq.TQ.vU.oL.0a.50.XS.HL.lF.hx.lp.US.lq.GN.Ft.Ez.rQ.BE.Ek.Fr.zx.Vj.I8.wX.8W.0f",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_396() {
    let k = 1;
    let max_levels = 50;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Zi.SJ.1F.UA.hz.sH.Hr.fh.Sl.OY.oJ.5f.C9.av.xy.Lt.kP.PM.O7.77.zZ.G2.og.zA.eZ.23.PO.k9.WR.a8.hE.qw.3P.1q.db.GQ.Fj.cw.j6.Px.7o.65.ES.fy.fI.g2.ut.pX",
         "Zi.SJ.1F.UA.hz.sH.Hr.fh.Sl.OY.oJ.5f.C9.av.xy.Lt.kP.PM.O7.77.zZ.G2.og.zA.eZ.23.PO.k9.WR.a8.hE.qw.3P.1q.db.GQ.Fj.cw.j6.Px.7o.65.ES.fy.fI.g2.ut.pX",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_397() {
    let k = 1;
    let max_levels = 50;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Tj.yp.DV.IX.4H.0W.Im.UH.jr.1j.yi.LN.LA.Ch.Xg.4Z.Bj.ZF.ak.i9.Wg.ia.oU.fm.jN.vO.vP.Xt.1j.oN.PQ.FM.GS.JE.UG.dD.nu.js.yz.lS.Kr.7a.Z9.DC.rd.aJ.Fz.51.3e",
         "Tj.yp.DV.IX.4H.0W.Im.UH.jr.1j.yi.LN.LA.Ch.Xg.4Z.Bj.ZF.ak.i9.Wg.ia.oU.fm.jN.vO.vP.Xt.1j.oN.PQ.FM.GS.JE.UG.dD.nu.js.yz.lS.Kr.7a.Z9.DC.rd.aJ.Fz.51.3e",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_398() {
    let k = 1;
    let max_levels = 100;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "xh",
         "xh",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_399() {
    let k = 1;
    let max_levels = 100;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "xw.P5",
         "xw.P5",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_400() {
    let k = 1;
    let max_levels = 100;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Lz.xt.g3.FK.bY.oK.Zy.lV.LN.Ha.Dr.kH.Dx.SK.P2.27.we.ao.OI.OZ.Fq.32.aB.U2.Y4",
         "Lz.xt.g3.FK.bY.oK.Zy.lV.LN.Ha.Dr.kH.Dx.SK.P2.27.we.ao.OI.OZ.Fq.32.aB.U2.Y4",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_401() {
    let k = 1;
    let max_levels = 100;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "xS.V1.66.9r.Xt.KL.50.BC.SG.iu.Op.VI.xu.un.Ju.oL.02.bw.6g.QI.mR.x1.oK.y9.AZ.6L.g3.1Z.Qg.fi.55.Aa.Xh.WY.Tm.Na.6Q.5i.uT.4t.eq.DQ.ni.7u.b2.WQ.2W.8C.4K.bw",
         "xS.V1.66.9r.Xt.KL.50.BC.SG.iu.Op.VI.xu.un.Ju.oL.02.bw.6g.QI.mR.x1.oK.y9.AZ.6L.g3.1Z.Qg.fi.55.Aa.Xh.WY.Tm.Na.6Q.5i.uT.4t.eq.DQ.ni.7u.b2.WQ.2W.8C.4K.bw",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_402() {
    let k = 1;
    let max_levels = 100;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Fn.dJ.oo.zI.Si.ZP.uJ.a4.7r.Wm.Y3.Jn.d8.uG.C4.Xu.JA.V2.pW.lC.eM.pA.u6.2Z.0L.B1.7a.wJ.Ac.Gc.Mi.iR.fn.On.Qk.iR.Hx.RR.T2.FI.yk.9B.M5.B8.qL.5P.iO.zd.Av.0v.yT.hm.6t.hc.hU.ne.io.OY.Cw.Mb.1R.Tb.LH.fe.26.B1.HF.92.ON.ui.kU.ww.0a.sn.jG",
         "Fn.dJ.oo.zI.Si.ZP.uJ.a4.7r.Wm.Y3.Jn.d8.uG.C4.Xu.JA.V2.pW.lC.eM.pA.u6.2Z.0L.B1.7a.wJ.Ac.Gc.Mi.iR.fn.On.Qk.iR.Hx.RR.T2.FI.yk.9B.M5.B8.qL.5P.iO.zd.Av.0v.yT.hm.6t.hc.hU.ne.io.OY.Cw.Mb.1R.Tb.LH.fe.26.B1.HF.92.ON.ui.kU.ww.0a.sn.jG",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_403() {
    let k = 1;
    let max_levels = 100;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "5b.qk.WW.AF.3G.Kd.rL.lh.FM.Er.dL.fp.Qz.SC.DM.GM.IB.SD.wg.Zq.wF.pk.vO.Ai.y2.E6.Yx.6K.FN.hR.Sw.4b.yz.eo.Fr.8S.dz.DT.eh.Sf.mx.A0.G8.2I.WM.Mu.TG.Qt.jt.so.wR.3x.UA.Jm.s0.Lu.Tm.kh.FR.47.xz.cS.Kp.Hn.E3.Db.Hz.9L.IG.cc.KC.dK.1u.Wg.ho.Bh.fJ.98.B0.es.Xs.xx.oE.vZ.aw.ru.ff.0g.0K.uF.v2.tI.6o.sb.LT.I0.O2.fI",
         "5b.qk.WW.AF.3G.Kd.rL.lh.FM.Er.dL.fp.Qz.SC.DM.GM.IB.SD.wg.Zq.wF.pk.vO.Ai.y2.E6.Yx.6K.FN.hR.Sw.4b.yz.eo.Fr.8S.dz.DT.eh.Sf.mx.A0.G8.2I.WM.Mu.TG.Qt.jt.so.wR.3x.UA.Jm.s0.Lu.Tm.kh.FR.47.xz.cS.Kp.Hn.E3.Db.Hz.9L.IG.cc.KC.dK.1u.Wg.ho.Bh.fJ.98.B0.es.Xs.xx.oE.vZ.aw.ru.ff.0g.0K.uF.v2.tI.6o.sb.LT.I0.O2.fI",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_404() {
    let k = 1;
    let max_levels = 100;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "nY.sl.XV.37.Lb.OT.8U.1b.yJ.bG.JO.He.Yh.2g.id.uy.Ih.aW.Kw.an.lR.WV.Wm.Tt.LS.QL.ma.Rq.nI.sk.mM.Pu.SW.5K.zY.8z.Cj.cd.sT.Ft.rK.Za.Nc.dD.Ey.Yl.Z9.qg.PQ.dy.hv.VT.ih.b1.Sq.s7.LE.TN.Kb.jg.z3.eG.Yp.6O.Gt.Bd.au.tc.uI.Nt.b5.tY.Zf.Bh.mJ.Ks.EQ.Q7.pl.65.3v.Nk.Xl.iV.i5.mp.6J.5F.Hn.vl.ar.fO.jd.15.bG.lu.0u.Tk.4k",
         "nY.sl.XV.37.Lb.OT.8U.1b.yJ.bG.JO.He.Yh.2g.id.uy.Ih.aW.Kw.an.lR.WV.Wm.Tt.LS.QL.ma.Rq.nI.sk.mM.Pu.SW.5K.zY.8z.Cj.cd.sT.Ft.rK.Za.Nc.dD.Ey.Yl.Z9.qg.PQ.dy.hv.VT.ih.b1.Sq.s7.LE.TN.Kb.jg.z3.eG.Yp.6O.Gt.Bd.au.tc.uI.Nt.b5.tY.Zf.Bh.mJ.Ks.EQ.Q7.pl.65.3v.Nk.Xl.iV.i5.mp.6J.5F.Hn.vl.ar.fO.jd.15.bG.lu.0u.Tk.4k",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_405() {
    let k = 2;
    let max_levels = 2;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "gZ",
         "gZ",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_406() {
    let k = 2;
    let max_levels = 4;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "c0",
         "c0",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_407() {
    let k = 2;
    let max_levels = 4;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "ac.qQ",
         "ac.qQ",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_408() {
    let k = 2;
    let max_levels = 4;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "16.Bp.xH",
         "16.Bp.xH",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_409() {
    let k = 2;
    let max_levels = 8;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "qB",
         "qB",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_410() {
    let k = 2;
    let max_levels = 8;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "SX.9P",
         "SX.9P",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_411() {
    let k = 2;
    let max_levels = 8;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "uu.Vc.D7.ro",
         "uu.Vc.D7.ro",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_412() {
    let k = 2;
    let max_levels = 8;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "zD.QZ.QO.C0.tZ.vH",
         "zD.QZ.QO.C0.tZ.vH",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_413() {
    let k = 2;
    let max_levels = 8;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "3a.LN.hA.yv.jE.wq.yM",
         "3a.LN.hA.yv.jE.wq.yM",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_414() {
    let k = 2;
    let max_levels = 10;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Ab",
         "Ab",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_415() {
    let k = 2;
    let max_levels = 10;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "yl.qi",
         "yl.qi",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_416() {
    let k = 2;
    let max_levels = 10;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "OL.I2.SO.ZP.sG",
         "OL.I2.SO.ZP.sG",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_417() {
    let k = 2;
    let max_levels = 10;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "eV.0l.rX.N9.Dk.BD.Ha",
         "eV.0l.rX.N9.Dk.BD.Ha",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_418() {
    let k = 2;
    let max_levels = 10;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Aw.6a.iq.HS.49.o7.Bd.9m",
         "Aw.6a.iq.HS.49.o7.Bd.9m",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_419() {
    let k = 2;
    let max_levels = 10;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "R7.3f.SH.zy.Ad.Sd.Ae.DK.Fb",
         "R7.3f.SH.zy.Ad.Sd.Ae.DK.Fb",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_420() {
    let k = 2;
    let max_levels = 50;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "40",
         "40",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_421() {
    let k = 2;
    let max_levels = 50;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "DJ.Qa",
         "DJ.Qa",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_422() {
    let k = 2;
    let max_levels = 50;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "hn.43.aT.xT.us.RW.9a.S1.H0.Q4.iT.GJ",
         "hn.43.aT.xT.us.RW.9a.S1.H0.Q4.iT.GJ",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_423() {
    let k = 2;
    let max_levels = 50;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "vb.Wy.Va.RP.5N.c9.yZ.tK.uN.OX.O9.CY.O0.sN.38.oR.yJ.j3.OP.wi.3i.gI.gq.O7.tl",
         "vb.Wy.Va.RP.5N.c9.yZ.tK.uN.OX.O9.CY.O0.sN.38.oR.yJ.j3.OP.wi.3i.gI.gq.O7.tl",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_424() {
    let k = 2;
    let max_levels = 50;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Ri.3o.dw.Lz.E4.1g.dn.H2.KB.Kb.mB.D3.M8.ga.hK.3Q.q3.q9.Ew.jo.tS.MI.e7.j5.QD.Wp.Ye.gy.ng.2Q.Lw.jm.Pr.kw.dF.oc.4l",
         "Ri.3o.dw.Lz.E4.1g.dn.H2.KB.Kb.mB.D3.M8.ga.hK.3Q.q3.q9.Ew.jo.tS.MI.e7.j5.QD.Wp.Ye.gy.ng.2Q.Lw.jm.Pr.kw.dF.oc.4l",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_425() {
    let k = 2;
    let max_levels = 50;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "AJ.pe.Gp.3q.at.MS.sT.TJ.sz.CC.zO.kT.IH.9Z.l3.zH.S9.1g.dK.u8.FI.bi.tf.TF.Ek.XM.ym.gr.A4.JU.Rh.dk.gT.8t.Bz.EN.Gg.o2.08.xt.OQ.gt.pX.JM.xZ.MW.0X.Ve",
         "AJ.pe.Gp.3q.at.MS.sT.TJ.sz.CC.zO.kT.IH.9Z.l3.zH.S9.1g.dK.u8.FI.bi.tf.TF.Ek.XM.ym.gr.A4.JU.Rh.dk.gT.8t.Bz.EN.Gg.o2.08.xt.OQ.gt.pX.JM.xZ.MW.0X.Ve",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_426() {
    let k = 2;
    let max_levels = 50;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "mm.0t.w4.yk.hB.Gz.F3.Y4.9q.mZ.TL.Ax.HF.MM.V6.Zc.bb.pX.la.EJ.OZ.XS.EY.Dz.Gf.cQ.CT.0Y.PO.3d.3P.ID.9a.Fv.Kq.Tp.c5.FR.sO.A3.YL.CR.fB.i0.7U.p4.XI.9l.mZ",
         "mm.0t.w4.yk.hB.Gz.F3.Y4.9q.mZ.TL.Ax.HF.MM.V6.Zc.bb.pX.la.EJ.OZ.XS.EY.Dz.Gf.cQ.CT.0Y.PO.3d.3P.ID.9a.Fv.Kq.Tp.c5.FR.sO.A3.YL.CR.fB.i0.7U.p4.XI.9l.mZ",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_427() {
    let k = 2;
    let max_levels = 100;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Kn",
         "Kn",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_428() {
    let k = 2;
    let max_levels = 100;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "sV.4P",
         "sV.4P",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_429() {
    let k = 2;
    let max_levels = 100;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "nc.Nz.5R.kg.QT.V1.nY.zP.Ur.ng.Lb.3f.ap.mH.Rm.Of.Xo.8Y.Es.UK.u3.LV.3V.w6.oI",
         "nc.Nz.5R.kg.QT.V1.nY.zP.Ur.ng.Lb.3f.ap.mH.Rm.Of.Xo.8Y.Es.UK.u3.LV.3V.w6.oI",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_430() {
    let k = 2;
    let max_levels = 100;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "gf.7e.Ob.dp.kb.hV.hr.EF.C0.5B.qN.C6.VI.3B.zE.9G.yT.JW.ZS.bm.C0.VE.fk.4Y.ZC.wQ.fH.t3.KU.df.nv.LS.9z.lI.Vj.7Q.1P.eg.2M.eU.Zi.Gk.9l.kR.bx.eL.S5.76.WC.Vn",
         "gf.7e.Ob.dp.kb.hV.hr.EF.C0.5B.qN.C6.VI.3B.zE.9G.yT.JW.ZS.bm.C0.VE.fk.4Y.ZC.wQ.fH.t3.KU.df.nv.LS.9z.lI.Vj.7Q.1P.eg.2M.eU.Zi.Gk.9l.kR.bx.eL.S5.76.WC.Vn",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_431() {
    let k = 2;
    let max_levels = 100;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "7Q.DB.yZ.X3.ik.cz.70.rJ.CQ.kn.ZV.Qd.Da.p2.KU.ag.MS.Z6.PV.65.y4.wU.9L.8l.kd.Ub.El.Sf.wT.cW.uE.MZ.Kk.lq.Ao.bg.4w.eC.y1.iu.OJ.Nr.Dm.7y.Xt.hy.NN.3F.vk.RE.BH.pf.Ds.Lq.sH.AD.jz.Xa.wY.eg.AK.FU.NG.Yp.oR.12.15.LZ.kA.U9.Za.yZ.Y6.QH.TT",
         "7Q.DB.yZ.X3.ik.cz.70.rJ.CQ.kn.ZV.Qd.Da.p2.KU.ag.MS.Z6.PV.65.y4.wU.9L.8l.kd.Ub.El.Sf.wT.cW.uE.MZ.Kk.lq.Ao.bg.4w.eC.y1.iu.OJ.Nr.Dm.7y.Xt.hy.NN.3F.vk.RE.BH.pf.Ds.Lq.sH.AD.jz.Xa.wY.eg.AK.FU.NG.Yp.oR.12.15.LZ.kA.U9.Za.yZ.Y6.QH.TT",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_432() {
    let k = 2;
    let max_levels = 100;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "45.uJ.ZI.2A.Hl.oj.8t.an.s4.3e.k8.Pg.OJ.Lg.Tf.zS.jG.2d.Rw.z5.u7.fw.AO.TO.R6.3M.C8.cJ.JC.YD.LE.Ti.G7.2o.pK.Pz.Ud.ho.8s.og.n0.3j.io.MU.Yz.EG.UP.Xh.Rs.RF.KC.kt.3z.HQ.cg.z4.WV.0a.q9.Va.7S.vy.Q3.Nd.Fp.2d.Uu.fs.pH.EO.u7.rI.UK.i4.RF.3R.2Z.Da.Il.nz.dv.Bz.kj.E6.lx.7X.Xg.P5.6B.SA.Vq.XE.pe.eF.MD.qx.Lb.Ta",
         "45.uJ.ZI.2A.Hl.oj.8t.an.s4.3e.k8.Pg.OJ.Lg.Tf.zS.jG.2d.Rw.z5.u7.fw.AO.TO.R6.3M.C8.cJ.JC.YD.LE.Ti.G7.2o.pK.Pz.Ud.ho.8s.og.n0.3j.io.MU.Yz.EG.UP.Xh.Rs.RF.KC.kt.3z.HQ.cg.z4.WV.0a.q9.Va.7S.vy.Q3.Nd.Fp.2d.Uu.fs.pH.EO.u7.rI.UK.i4.RF.3R.2Z.Da.Il.nz.dv.Bz.kj.E6.lx.7X.Xg.P5.6B.SA.Vq.XE.pe.eF.MD.qx.Lb.Ta",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_433() {
    let k = 2;
    let max_levels = 100;
    let gamma = 1;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "p2.O3.U2.VS.3h.fA.mw.Sp.id.rK.45.jx.ik.fv.gC.5K.I7.vL.ke.yy.K0.s5.OY.4g.xx.t8.kZ.mm.WH.wX.Ph.s1.wD.MR.KT.fq.ix.wr.Sq.Vr.hW.Dk.vA.6a.za.NT.FF.Hi.ki.vJ.fH.YE.4I.ce.Wy.J3.lH.kX.lK.EH.F8.0m.7x.bv.zz.XM.Xg.33.su.5f.6T.j3.KK.2d.5V.Tv.21.Pd.1g.eh.FM.H6.Hx.GL.PT.SD.sM.xl.5a.0I.G4.qo.Xy.3m.G6.Wn.ij.Rm.Zu",
         "p2.O3.U2.VS.3h.fA.mw.Sp.id.rK.45.jx.ik.fv.gC.5K.I7.vL.ke.yy.K0.s5.OY.4g.xx.t8.kZ.mm.WH.wX.Ph.s1.wD.MR.KT.fq.ix.wr.Sq.Vr.hW.Dk.vA.6a.za.NT.FF.Hi.ki.vJ.fH.YE.4I.ce.Wy.J3.lH.kX.lK.EH.F8.0m.7x.bv.zz.XM.Xg.33.su.5f.6T.j3.KK.2d.5V.Tv.21.Pd.1g.eh.FM.H6.Hx.GL.PT.SD.sM.xl.5a.0I.G4.qo.Xy.3m.G6.Wn.ij.Rm.Zu",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_434() {
    let k = 2;
    let max_levels = 2;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "PG",
         "PG",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_435() {
    let k = 2;
    let max_levels = 4;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "m2",
         "m2",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_436() {
    let k = 2;
    let max_levels = 4;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "pz.DC",
         "pz.DC",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_437() {
    let k = 2;
    let max_levels = 4;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "jT.VX.Ie",
         "jT.VX.Ie",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_438() {
    let k = 2;
    let max_levels = 8;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Jt",
         "Jt",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_439() {
    let k = 2;
    let max_levels = 8;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "xB.Fz",
         "xB.Fz",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_440() {
    let k = 2;
    let max_levels = 8;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "5U.8p.Ef.Gr",
         "5U.8p.Ef.Gr",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_441() {
    let k = 2;
    let max_levels = 8;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "7m.SR.gr.8e.wY.kd",
         "7m.SR.gr.8e.wY.kd",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_442() {
    let k = 2;
    let max_levels = 8;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "qU.Qt.rC.LE.l6.MQ.Co",
         "qU.Qt.rC.LE.l6.MQ.Co",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_443() {
    let k = 2;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "bQ",
         "bQ",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_444() {
    let k = 2;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "7X.Vu",
         "7X.Vu",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_445() {
    let k = 2;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "CD.bg.7d.1q.CQ",
         "CD.bg.7d.1q.CQ",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_446() {
    let k = 2;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "zf.mh.BR.aZ.mZ.Z5.Mm",
         "zf.mh.BR.aZ.mZ.Z5.Mm",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_447() {
    let k = 2;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Oi.MR.Gl.8i.bq.MA.v2.vV",
         "Oi.MR.Gl.8i.bq.MA.v2.vV",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_448() {
    let k = 2;
    let max_levels = 10;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "dr.6R.gu.GY.iJ.fO.6d.Xm.Q0",
         "dr.6R.gu.GY.iJ.fO.6d.Xm.Q0",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_449() {
    let k = 2;
    let max_levels = 50;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "VK",
         "VK",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_450() {
    let k = 2;
    let max_levels = 50;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "N2.2z",
         "N2.2z",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_451() {
    let k = 2;
    let max_levels = 50;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "ff.IY.nn.yR.wn.et.Xu.rJ.CO.A2.Sq.kJ",
         "ff.IY.nn.yR.wn.et.Xu.rJ.CO.A2.Sq.kJ",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_452() {
    let k = 2;
    let max_levels = 50;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "H5.Fp.Ni.dn.TF.uU.Ki.ih.17.n2.oP.Jx.Kp.JE.fq.jq.xG.49.xp.5W.KC.w8.Ql.PH.VL",
         "H5.Fp.Ni.dn.TF.uU.Ki.ih.17.n2.oP.Jx.Kp.JE.fq.jq.xG.49.xp.5W.KC.w8.Ql.PH.VL",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_453() {
    let k = 2;
    let max_levels = 50;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "kK.M4.gJ.wx.wL.aT.zr.oS.uA.Wd.Yo.98.0Y.xD.IK.ZU.TD.qN.h8.th.sT.PX.d6.ta.E3.oc.Ex.1k.5d.vA.au.kH.aL.lO.9n.Ep.ax",
         "kK.M4.gJ.wx.wL.aT.zr.oS.uA.Wd.Yo.98.0Y.xD.IK.ZU.TD.qN.h8.th.sT.PX.d6.ta.E3.oc.Ex.1k.5d.vA.au.kH.aL.lO.9n.Ep.ax",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_454() {
    let k = 2;
    let max_levels = 50;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "If.gi.5H.yE.Q5.df.g5.Vp.tr.xj.Xq.8P.oW.JA.Qr.jC.b1.Og.nW.c8.Dk.QR.Mn.P0.cY.JD.k4.Dc.FT.rF.wD.eM.6n.we.3K.v8.yD.Lr.ew.R2.Zt.6h.kW.KA.Yg.RT.rS.VE",
         "If.gi.5H.yE.Q5.df.g5.Vp.tr.xj.Xq.8P.oW.JA.Qr.jC.b1.Og.nW.c8.Dk.QR.Mn.P0.cY.JD.k4.Dc.FT.rF.wD.eM.6n.we.3K.v8.yD.Lr.ew.R2.Zt.6h.kW.KA.Yg.RT.rS.VE",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_455() {
    let k = 2;
    let max_levels = 50;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "bq.bL.qZ.WV.sA.TF.4f.TL.Rj.92.DZ.41.Rc.8k.Tg.9S.zd.If.t0.av.VG.1H.Jq.H3.6X.rF.YV.SG.QR.xz.OX.pP.fN.Ou.fg.zY.ca.Sb.Zp.RD.rX.p4.0p.RD.BI.CS.mt.Xb.q4",
         "bq.bL.qZ.WV.sA.TF.4f.TL.Rj.92.DZ.41.Rc.8k.Tg.9S.zd.If.t0.av.VG.1H.Jq.H3.6X.rF.YV.SG.QR.xz.OX.pP.fN.Ou.fg.zY.ca.Sb.Zp.RD.rX.p4.0p.RD.BI.CS.mt.Xb.q4",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_456() {
    let k = 2;
    let max_levels = 100;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Sc",
         "Sc",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_457() {
    let k = 2;
    let max_levels = 100;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "wW.M1",
         "wW.M1",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_458() {
    let k = 2;
    let max_levels = 100;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "06.gV.pD.1i.OL.HR.TP.Hf.PK.Sh.oh.CM.A3.hg.z2.Fg.2c.Nj.ub.7K.e9.M4.UQ.cu.pO",
         "06.gV.pD.1i.OL.HR.TP.Hf.PK.Sh.oh.CM.A3.hg.z2.Fg.2c.Nj.ub.7K.e9.M4.UQ.cu.pO",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_459() {
    let k = 2;
    let max_levels = 100;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "e5.rj.b6.4E.bX.4K.a4.Ch.cC.Wg.xo.ho.kg.Y8.Qa.hX.Ia.Zr.XV.vz.vu.w7.Ud.pq.fd.Uo.sE.TC.Ke.1c.5Y.LX.0i.zs.bR.dX.bE.ZG.RA.wz.fu.74.y5.Gh.Qm.TQ.2y.2L.N3.aP",
         "e5.rj.b6.4E.bX.4K.a4.Ch.cC.Wg.xo.ho.kg.Y8.Qa.hX.Ia.Zr.XV.vz.vu.w7.Ud.pq.fd.Uo.sE.TC.Ke.1c.5Y.LX.0i.zs.bR.dX.bE.ZG.RA.wz.fu.74.y5.Gh.Qm.TQ.2y.2L.N3.aP",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_460() {
    let k = 2;
    let max_levels = 100;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "sG.Tg.PE.lX.OH.Wo.Uw.AG.qe.37.yF.JN.86.qM.8o.ok.qL.S7.hp.7y.Ok.lk.XL.Vk.a1.tt.it.C0.3v.5c.Uq.g1.SY.4A.C4.ai.KY.Ph.KD.89.wS.OK.iR.YZ.pb.qA.q9.ZI.ik.9X.es.wq.el.lN.Qm.v1.P0.oW.jc.p1.0c.nO.Z3.a3.T3.XR.Yg.wJ.le.Xo.VS.VE.LC.TZ.Qr",
         "sG.Tg.PE.lX.OH.Wo.Uw.AG.qe.37.yF.JN.86.qM.8o.ok.qL.S7.hp.7y.Ok.lk.XL.Vk.a1.tt.it.C0.3v.5c.Uq.g1.SY.4A.C4.ai.KY.Ph.KD.89.wS.OK.iR.YZ.pb.qA.q9.ZI.ik.9X.es.wq.el.lN.Qm.v1.P0.oW.jc.p1.0c.nO.Z3.a3.T3.XR.Yg.wJ.le.Xo.VS.VE.LC.TZ.Qr",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_461() {
    let k = 2;
    let max_levels = 100;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "g2.BW.Ty.52.ek.C5.Jz.Ls.hi.Dn.Jy.L2.CX.WG.QF.yu.Zk.o5.OH.AO.o4.Kb.Ak.tX.9j.QV.dg.xc.n8.RU.FL.my.br.sS.zG.FV.3e.NK.zO.7F.N7.z5.0Y.PQ.2u.yo.Ar.S2.LG.JS.W3.tB.Sy.5D.K7.CN.rh.t9.LB.yZ.bX.J6.HM.w9.za.rt.XR.vH.W8.0I.vo.jh.ZR.Xc.Kz.NC.ag.mm.Rz.ml.rb.su.6D.kL.ub.XP.V7.rs.2Z.SG.Kx.Kt.rv.h3.Y1.Gc.ln.E6",
         "g2.BW.Ty.52.ek.C5.Jz.Ls.hi.Dn.Jy.L2.CX.WG.QF.yu.Zk.o5.OH.AO.o4.Kb.Ak.tX.9j.QV.dg.xc.n8.RU.FL.my.br.sS.zG.FV.3e.NK.zO.7F.N7.z5.0Y.PQ.2u.yo.Ar.S2.LG.JS.W3.tB.Sy.5D.K7.CN.rh.t9.LB.yZ.bX.J6.HM.w9.za.rt.XR.vH.W8.0I.vo.jh.ZR.Xc.Kz.NC.ag.mm.Rz.ml.rb.su.6D.kL.ub.XP.V7.rs.2Z.SG.Kx.Kt.rv.h3.Y1.Gc.ln.E6",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_462() {
    let k = 2;
    let max_levels = 100;
    let gamma = 4;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "1I.hp.h9.6z.0Q.XF.no.Us.ba.xg.Kt.Mk.50.g9.w8.SU.dc.mc.Cw.16.pX.Vn.sD.wH.hg.9P.MP.J7.Qh.of.qF.sM.B0.gr.G5.gB.Fi.Im.P5.Gw.WJ.pR.ib.3Y.8V.3f.zJ.7u.Dx.JN.n4.FX.QS.sW.CD.e4.Iw.i7.dC.Ay.n5.b0.hE.xe.YD.NX.Qa.HU.4t.Pl.PP.Cm.m2.zI.X2.F9.oU.ix.WW.5E.zI.FM.LB.cT.78.Vt.1v.QN.PK.Ks.C8.jn.Pw.GC.cz.DO.t4.Y2.y5",
         "1I.hp.h9.6z.0Q.XF.no.Us.ba.xg.Kt.Mk.50.g9.w8.SU.dc.mc.Cw.16.pX.Vn.sD.wH.hg.9P.MP.J7.Qh.of.qF.sM.B0.gr.G5.gB.Fi.Im.P5.Gw.WJ.pR.ib.3Y.8V.3f.zJ.7u.Dx.JN.n4.FX.QS.sW.CD.e4.Iw.i7.dC.Ay.n5.b0.hE.xe.YD.NX.Qa.HU.4t.Pl.PP.Cm.m2.zI.X2.F9.oU.ix.WW.5E.zI.FM.LB.cT.78.Vt.1v.QN.PK.Ks.C8.jn.Pw.GC.cz.DO.t4.Y2.y5",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_463() {
    let k = 2;
    let max_levels = 2;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "lE",
         "lE",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_464() {
    let k = 2;
    let max_levels = 4;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "3m",
         "3m",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_465() {
    let k = 2;
    let max_levels = 4;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "1p.eB",
         "1p.eB",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_466() {
    let k = 2;
    let max_levels = 4;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "zY.QU.PP",
         "zY.QU.PP",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_467() {
    let k = 2;
    let max_levels = 8;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "0Q",
         "0Q",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_468() {
    let k = 2;
    let max_levels = 8;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "BM.pW",
         "BM.pW",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_469() {
    let k = 2;
    let max_levels = 8;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "fB.es.E8.pa",
         "fB.es.E8.pa",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_470() {
    let k = 2;
    let max_levels = 8;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "bK.YA.pL.Ve.0j.Dx",
         "bK.YA.pL.Ve.0j.Dx",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_471() {
    let k = 2;
    let max_levels = 8;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "ZK.xK.Eh.R3.UA.0w.SI",
         "ZK.xK.Eh.R3.UA.0w.SI",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_472() {
    let k = 2;
    let max_levels = 10;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "6p",
         "6p",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_473() {
    let k = 2;
    let max_levels = 10;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "is.he",
         "is.he",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_474() {
    let k = 2;
    let max_levels = 10;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "oR.FM.aM.KT.c2",
         "oR.FM.aM.KT.c2",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_475() {
    let k = 2;
    let max_levels = 10;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "qu.Jl.Sy.FN.Wk.Hf.jh",
         "qu.Jl.Sy.FN.Wk.Hf.jh",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_476() {
    let k = 2;
    let max_levels = 10;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Yg.Mv.Qh.cG.cH.JG.3k.lc",
         "Yg.Mv.Qh.cG.cH.JG.3k.lc",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_477() {
    let k = 2;
    let max_levels = 10;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "bg.TE.UI.b0.YJ.I1.u8.pt.b7",
         "bg.TE.UI.b0.YJ.I1.u8.pt.b7",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_478() {
    let k = 2;
    let max_levels = 50;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "aS",
         "aS",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_479() {
    let k = 2;
    let max_levels = 50;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "HT.Co",
         "HT.Co",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_480() {
    let k = 2;
    let max_levels = 50;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "jq.2H.0b.ip.zr.nM.kc.VA.jD.7O.C6.Nv",
         "jq.2H.0b.ip.zr.nM.kc.VA.jD.7O.C6.Nv",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_481() {
    let k = 2;
    let max_levels = 50;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "7p.Sq.H6.wD.Pp.vT.Xe.oS.ID.da.hk.Op.9G.Yr.Mn.F8.f8.oJ.pP.Jj.Dp.q1.2O.Sq.x7",
         "7p.Sq.H6.wD.Pp.vT.Xe.oS.ID.da.hk.Op.9G.Yr.Mn.F8.f8.oJ.pP.Jj.Dp.q1.2O.Sq.x7",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_482() {
    let k = 2;
    let max_levels = 50;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "RN.LW.GU.gf.hP.xe.pw.Ls.Th.Mc.0i.3a.bo.mE.5E.nn.q9.em.UB.81.xE.xq.TC.VB.1Q.Oa.GW.Ah.Hp.RR.yy.jC.x9.et.KP.uh.5h",
         "RN.LW.GU.gf.hP.xe.pw.Ls.Th.Mc.0i.3a.bo.mE.5E.nn.q9.em.UB.81.xE.xq.TC.VB.1Q.Oa.GW.Ah.Hp.RR.yy.jC.x9.et.KP.uh.5h",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_483() {
    let k = 2;
    let max_levels = 50;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "yN.RV.7k.rt.rK.D2.P7.Tn.WN.e7.15.Py.qv.Db.A3.QB.aI.2B.xu.da.gx.KI.Bg.ma.FZ.ZL.bg.VU.6j.fS.Hc.eH.Lk.Ha.7j.Qu.eW.2A.yA.9s.f0.bI.5w.4M.XW.Po.Gs.ca",
         "yN.RV.7k.rt.rK.D2.P7.Tn.WN.e7.15.Py.qv.Db.A3.QB.aI.2B.xu.da.gx.KI.Bg.ma.FZ.ZL.bg.VU.6j.fS.Hc.eH.Lk.Ha.7j.Qu.eW.2A.yA.9s.f0.bI.5w.4M.XW.Po.Gs.ca",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_484() {
    let k = 2;
    let max_levels = 50;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "sW.83.Ri.Hg.Yz.KH.6E.V5.rC.N7.vW.WT.o6.SM.ne.AH.2W.ON.YU.Ei.O7.j1.mh.UC.16.Oc.l9.I7.0y.c4.nW.Jh.Sm.pE.Eb.Ek.sS.kU.fv.FD.FB.4M.CB.Tw.3M.Hm.v2.Ih.b6",
         "sW.83.Ri.Hg.Yz.KH.6E.V5.rC.N7.vW.WT.o6.SM.ne.AH.2W.ON.YU.Ei.O7.j1.mh.UC.16.Oc.l9.I7.0y.c4.nW.Jh.Sm.pE.Eb.Ek.sS.kU.fv.FD.FB.4M.CB.Tw.3M.Hm.v2.Ih.b6",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_485() {
    let k = 2;
    let max_levels = 100;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "BX",
         "BX",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_486() {
    let k = 2;
    let max_levels = 100;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "2v.Jm",
         "2v.Jm",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_487() {
    let k = 2;
    let max_levels = 100;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Dt.qa.jT.0e.8a.aY.Cc.XF.DC.uC.ge.aW.8R.Jz.vV.VA.Ac.If.nt.81.QC.We.ta.Wa.zy",
         "Dt.qa.jT.0e.8a.aY.Cc.XF.DC.uC.ge.aW.8R.Jz.vV.VA.Ac.If.nt.81.QC.We.ta.Wa.zy",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_488() {
    let k = 2;
    let max_levels = 100;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "qV.Fn.eS.Ri.jl.s0.wS.ZW.UV.6e.Ao.cZ.xV.Kf.3L.Jq.AL.Ev.JM.IX.UP.HL.kz.la.xC.Ck.TB.Tu.1R.w5.bT.ro.d6.fQ.W8.v9.pR.a1.g3.rO.Qg.2v.2A.IK.Tk.9O.M8.Dg.Z1.fo",
         "qV.Fn.eS.Ri.jl.s0.wS.ZW.UV.6e.Ao.cZ.xV.Kf.3L.Jq.AL.Ev.JM.IX.UP.HL.kz.la.xC.Ck.TB.Tu.1R.w5.bT.ro.d6.fQ.W8.v9.pR.a1.g3.rO.Qg.2v.2A.IK.Tk.9O.M8.Dg.Z1.fo",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_489() {
    let k = 2;
    let max_levels = 100;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "GA.i5.pS.UZ.Qq.4j.Zw.In.XI.ed.nZ.BH.Bb.tK.1F.Ax.cw.Gk.I9.KI.d2.RE.Bt.2T.0Q.PC.WY.Zq.na.AI.t7.W3.KU.04.cQ.hM.V9.oH.lu.r7.mK.T1.Fj.RL.xk.M3.x2.mw.GA.iq.PU.1P.zA.Wi.md.UT.wB.hw.V5.Q0.Es.sM.mK.7x.fW.yL.FM.0c.zx.Ys.kM.ib.Ay.0f.18",
         "GA.i5.pS.UZ.Qq.4j.Zw.In.XI.ed.nZ.BH.Bb.tK.1F.Ax.cw.Gk.I9.KI.d2.RE.Bt.2T.0Q.PC.WY.Zq.na.AI.t7.W3.KU.04.cQ.hM.V9.oH.lu.r7.mK.T1.Fj.RL.xk.M3.x2.mw.GA.iq.PU.1P.zA.Wi.md.UT.wB.hw.V5.Q0.Es.sM.mK.7x.fW.yL.FM.0c.zx.Ys.kM.ib.Ay.0f.18",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_490() {
    let k = 2;
    let max_levels = 100;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "8N.4d.9M.IZ.8M.4p.P4.Xv.33.Aw.QG.6q.mb.Lx.Y5.fP.Qa.cv.ii.dZ.DD.eU.i1.3Z.rK.hh.Ph.ak.tL.Zv.C6.Uu.2d.nj.GU.kN.Cl.lf.3E.K3.EM.3b.L7.xm.8b.lY.e3.pf.4m.ux.VQ.yP.hQ.mL.mi.Nu.TU.VK.lU.W9.bF.W8.42.Yg.oM.FT.Gn.Vs.Yy.b2.xy.YO.yz.Pv.qB.yE.BJ.E1.B8.4V.Y4.cJ.D2.al.E3.9o.GK.Ob.u1.1r.k7.Bw.CX.B7.6G.sR.Xh.dv",
         "8N.4d.9M.IZ.8M.4p.P4.Xv.33.Aw.QG.6q.mb.Lx.Y5.fP.Qa.cv.ii.dZ.DD.eU.i1.3Z.rK.hh.Ph.ak.tL.Zv.C6.Uu.2d.nj.GU.kN.Cl.lf.3E.K3.EM.3b.L7.xm.8b.lY.e3.pf.4m.ux.VQ.yP.hQ.mL.mi.Nu.TU.VK.lU.W9.bF.W8.42.Yg.oM.FT.Gn.Vs.Yy.b2.xy.YO.yz.Pv.qB.yE.BJ.E1.B8.4V.Y4.cJ.D2.al.E3.9o.GK.Ob.u1.1r.k7.Bw.CX.B7.6G.sR.Xh.dv",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_491() {
    let k = 2;
    let max_levels = 100;
    let gamma = 128;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "tE.KA.GF.xQ.TR.ch.gW.ex.j9.X8.Gi.d4.l9.Df.bQ.So.Jj.RE.Md.Vr.Z5.oP.3J.gC.a9.Fe.B2.Pa.7t.lJ.NH.Fj.66.ie.5P.lP.PT.YC.rL.NJ.QQ.JO.Wi.xh.Ve.Wy.xJ.tv.8V.8E.kb.t1.74.es.wL.eQ.5n.GR.C8.7V.m2.aN.4F.CW.C1.io.SS.mg.uw.Fj.dN.YC.si.ib.Hd.6O.up.R0.We.Eu.in.KN.uu.bN.mH.Xj.uB.xH.ip.zz.dW.FC.Xd.9h.ma.i9.cE.KP.RE",
         "tE.KA.GF.xQ.TR.ch.gW.ex.j9.X8.Gi.d4.l9.Df.bQ.So.Jj.RE.Md.Vr.Z5.oP.3J.gC.a9.Fe.B2.Pa.7t.lJ.NH.Fj.66.ie.5P.lP.PT.YC.rL.NJ.QQ.JO.Wi.xh.Ve.Wy.xJ.tv.8V.8E.kb.t1.74.es.wL.eQ.5n.GR.C8.7V.m2.aN.4F.CW.C1.io.SS.mg.uw.Fj.dN.YC.si.ib.Hd.6O.up.R0.We.Eu.in.KN.uu.bN.mH.Xj.uB.xH.ip.zz.dW.FC.Xd.9h.ma.i9.cE.KP.RE",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_492() {
    let k = 2;
    let max_levels = 2;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Ko",
         "Ko",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_493() {
    let k = 2;
    let max_levels = 4;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "6m",
         "6m",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_494() {
    let k = 2;
    let max_levels = 4;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "IG.Eo",
         "IG.Eo",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_495() {
    let k = 2;
    let max_levels = 4;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "LM.Yi.Lg",
         "LM.Yi.Lg",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_496() {
    let k = 2;
    let max_levels = 8;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "AH",
         "AH",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_497() {
    let k = 2;
    let max_levels = 8;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "6p.GI",
         "6p.GI",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_498() {
    let k = 2;
    let max_levels = 8;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "76.l0.V9.XO",
         "76.l0.V9.XO",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_499() {
    let k = 2;
    let max_levels = 8;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "gr.La.hM.sS.Q6.LN",
         "gr.La.hM.sS.Q6.LN",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_500() {
    let k = 2;
    let max_levels = 8;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Fy.jU.cU.KO.Bz.Q2.Ed",
         "Fy.jU.cU.KO.Bz.Q2.Ed",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_501() {
    let k = 2;
    let max_levels = 10;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "EI",
         "EI",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_502() {
    let k = 2;
    let max_levels = 10;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Ah.Ib",
         "Ah.Ib",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_503() {
    let k = 2;
    let max_levels = 10;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "ys.YP.7J.5K.Sa",
         "ys.YP.7J.5K.Sa",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_504() {
    let k = 2;
    let max_levels = 10;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "EP.PD.Q9.8w.LK.Zg.yB",
         "EP.PD.Q9.8w.LK.Zg.yB",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_505() {
    let k = 2;
    let max_levels = 10;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Bi.aI.U8.Xe.iq.Zh.sw.Ew",
         "Bi.aI.U8.Xe.iq.Zh.sw.Ew",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_506() {
    let k = 2;
    let max_levels = 10;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "YS.Cc.cX.km.6p.DO.Di.3F.NQ",
         "YS.Cc.cX.km.6p.DO.Di.3F.NQ",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_507() {
    let k = 2;
    let max_levels = 50;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "j4",
         "j4",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_508() {
    let k = 2;
    let max_levels = 50;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "im.dW",
         "im.dW",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_509() {
    let k = 2;
    let max_levels = 50;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Ez.pe.Yt.a4.d7.Eo.11.4y.Am.3E.Hk.rZ",
         "Ez.pe.Yt.a4.d7.Eo.11.4y.Am.3E.Hk.rZ",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_510() {
    let k = 2;
    let max_levels = 50;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "oA.4M.5X.Yn.6h.hg.9g.30.7i.mA.51.un.QY.BG.yq.EF.lL.tL.SV.zL.h4.do.z9.sr.au",
         "oA.4M.5X.Yn.6h.hg.9g.30.7i.mA.51.un.QY.BG.yq.EF.lL.tL.SV.zL.h4.do.z9.sr.au",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_511() {
    let k = 2;
    let max_levels = 50;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "zp.G2.gD.35.ZB.o5.tj.Sf.a0.Sn.wc.xS.bZ.ci.eQ.T2.RX.b5.qA.nJ.XD.kt.Hc.ii.nE.Ji.oW.UQ.S1.bg.D2.Vh.u2.Ju.Oc.pw.ak",
         "zp.G2.gD.35.ZB.o5.tj.Sf.a0.Sn.wc.xS.bZ.ci.eQ.T2.RX.b5.qA.nJ.XD.kt.Hc.ii.nE.Ji.oW.UQ.S1.bg.D2.Vh.u2.Ju.Oc.pw.ak",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_512() {
    let k = 2;
    let max_levels = 50;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Tk.jK.9v.be.MP.1J.L2.T6.ml.Zs.jP.JB.pu.dv.VP.Dr.BK.AA.sL.Ba.ag.w4.Mq.Wp.e5.RL.1t.wh.W4.QY.ns.NE.H1.6b.AM.4y.le.mv.vt.8K.Cp.z8.N7.OB.yc.B3.AG.rQ",
         "Tk.jK.9v.be.MP.1J.L2.T6.ml.Zs.jP.JB.pu.dv.VP.Dr.BK.AA.sL.Ba.ag.w4.Mq.Wp.e5.RL.1t.wh.W4.QY.ns.NE.H1.6b.AM.4y.le.mv.vt.8K.Cp.z8.N7.OB.yc.B3.AG.rQ",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_513() {
    let k = 2;
    let max_levels = 50;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "ne.3p.l7.hm.dm.ta.3Y.ZE.yG.cU.CV.wo.DL.RW.UJ.EP.tS.Fz.bf.1R.8i.Ep.dp.eh.AF.ka.Tj.XF.Rc.md.su.Jp.lb.0v.V0.in.4y.ln.oP.7n.Tn.J8.Rx.ey.P4.HT.Kx.1o.kq",
         "ne.3p.l7.hm.dm.ta.3Y.ZE.yG.cU.CV.wo.DL.RW.UJ.EP.tS.Fz.bf.1R.8i.Ep.dp.eh.AF.ka.Tj.XF.Rc.md.su.Jp.lb.0v.V0.in.4y.ln.oP.7n.Tn.J8.Rx.ey.P4.HT.Kx.1o.kq",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_514() {
    let k = 2;
    let max_levels = 100;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "44",
         "44",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_515() {
    let k = 2;
    let max_levels = 100;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "kk.dV",
         "kk.dV",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_516() {
    let k = 2;
    let max_levels = 100;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "ez.Iq.PU.DO.0E.UY.IJ.4p.0o.cy.lB.3G.v3.fu.L9.0r.sk.tj.i1.NW.UE.XK.Z1.zg.hJ",
         "ez.Iq.PU.DO.0E.UY.IJ.4p.0o.cy.lB.3G.v3.fu.L9.0r.sk.tj.i1.NW.UE.XK.Z1.zg.hJ",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_517() {
    let k = 2;
    let max_levels = 100;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "3O.0u.Rw.lE.1Y.Nv.lE.zr.fY.5k.Cb.tI.QL.v6.u2.VP.vb.WK.mW.Zt.wk.WF.gt.As.GH.ss.CB.h0.3o.1w.wJ.DL.1e.lz.yg.WY.l9.aW.ud.RR.qz.7k.9Y.Ft.17.Xd.mh.PA.1x.jJ",
         "3O.0u.Rw.lE.1Y.Nv.lE.zr.fY.5k.Cb.tI.QL.v6.u2.VP.vb.WK.mW.Zt.wk.WF.gt.As.GH.ss.CB.h0.3o.1w.wJ.DL.1e.lz.yg.WY.l9.aW.ud.RR.qz.7k.9Y.Ft.17.Xd.mh.PA.1x.jJ",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_518() {
    let k = 2;
    let max_levels = 100;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Gi.cm.Sz.I9.KY.5d.7R.IV.VS.Jl.ds.bl.I9.oS.Kx.za.zZ.DX.P1.bf.uZ.TZ.WC.5Q.yQ.ZQ.cI.8s.Xi.LM.Km.fK.If.lt.LJ.Fe.os.QR.6a.wV.DQ.am.e9.Vo.hM.uJ.cX.jP.CP.wh.CD.Q8.Ja.q6.ax.pu.aM.WT.Di.qE.oX.Ve.4f.yq.V4.iN.fi.Mk.8L.xI.8R.P2.Ld.Uz.yF",
         "Gi.cm.Sz.I9.KY.5d.7R.IV.VS.Jl.ds.bl.I9.oS.Kx.za.zZ.DX.P1.bf.uZ.TZ.WC.5Q.yQ.ZQ.cI.8s.Xi.LM.Km.fK.If.lt.LJ.Fe.os.QR.6a.wV.DQ.am.e9.Vo.hM.uJ.cX.jP.CP.wh.CD.Q8.Ja.q6.ax.pu.aM.WT.Di.qE.oX.Ve.4f.yq.V4.iN.fi.Mk.8L.xI.8R.P2.Ld.Uz.yF",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_519() {
    let k = 2;
    let max_levels = 100;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "t0.Gz.78.V1.JF.jM.Er.Di.e7.N5.nd.WA.YW.4n.Ky.86.2N.ES.Rb.8e.lz.F1.Y4.gc.0n.wu.W6.Rr.sC.Ik.wk.OE.AX.w6.BS.i1.YI.wP.kb.Hw.M7.s1.UW.Zd.0C.ho.m9.2q.mH.df.bH.AO.nR.Bt.pT.fR.yg.7F.ve.B5.Un.51.2m.wn.La.Gh.Yd.id.Ca.xh.lO.g5.5O.sk.T4.IP.lL.oD.z5.cI.pY.S9.26.MO.ra.86.lx.ug.Aj.3i.xH.1Z.ua.Cx.cN.nd.3x.T2",
         "t0.Gz.78.V1.JF.jM.Er.Di.e7.N5.nd.WA.YW.4n.Ky.86.2N.ES.Rb.8e.lz.F1.Y4.gc.0n.wu.W6.Rr.sC.Ik.wk.OE.AX.w6.BS.i1.YI.wP.kb.Hw.M7.s1.UW.Zd.0C.ho.m9.2q.mH.df.bH.AO.nR.Bt.pT.fR.yg.7F.ve.B5.Un.51.2m.wn.La.Gh.Yd.id.Ca.xh.lO.g5.5O.sk.T4.IP.lL.oD.z5.cI.pY.S9.26.MO.ra.86.lx.ug.Aj.3i.xH.1Z.ua.Cx.cN.nd.3x.T2",
         vec![],
    );
}

#[test]
fn hibkem1_auto_gen_test_520() {
    let k = 2;
    let max_levels = 100;
    let gamma = 256;
    let scheme = HIBKEM1::new(k, max_levels, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "af.1g.hW.KD.DS.zW.vo.bw.zD.rU.QM.qC.7E.P2.XD.b1.ZF.l5.uN.Ea.rC.Jv.l8.pp.Oa.FK.EA.oc.k6.cQ.eC.Kw.wT.JT.KF.mY.RI.PY.yl.4J.Ob.7N.cR.h4.eP.eC.Cu.40.LT.cU.ai.XH.zA.Dk.5L.Tw.b2.DZ.Bv.hd.7V.3n.yv.lH.nj.rh.XJ.N4.Rn.Cr.2Z.OP.Mz.1B.Tn.rF.Na.MH.TS.Od.Ms.kR.iA.V2.4O.bK.7D.t4.qN.Ds.Bj.WD.Ki.Cj.1N.rv.ae.0S.g0",
         "af.1g.hW.KD.DS.zW.vo.bw.zD.rU.QM.qC.7E.P2.XD.b1.ZF.l5.uN.Ea.rC.Jv.l8.pp.Oa.FK.EA.oc.k6.cQ.eC.Kw.wT.JT.KF.mY.RI.PY.yl.4J.Ob.7N.cR.h4.eP.eC.Cu.40.LT.cU.ai.XH.zA.Dk.5L.Tw.b2.DZ.Bv.hd.7V.3n.yv.lH.nj.rh.XJ.N4.Rn.Cr.2Z.OP.Mz.1B.Tn.rF.Na.MH.TS.Od.Ms.kR.iA.V2.4O.bK.7D.t4.qN.Ds.Bj.WD.Ki.Cj.1N.rv.ae.0S.g0",
         vec![],
    );
}

