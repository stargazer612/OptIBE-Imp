mod common;
pub use common::*;

use ibe_schemes::standard::unbounded_hibe::UnboundedHIBE;

#[test]
fn unbounded_hibe_auto_gen_test_1() {
   let k = 1;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "5K", "5K");
}

#[test]
fn unbounded_hibe_auto_gen_test_2() {
   let k = 1;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "cO", "cO.Rg");
}

#[test]
fn unbounded_hibe_auto_gen_test_3() {
   let k = 1;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "vi.EH", "vi.EH");
}

#[test]
fn unbounded_hibe_auto_gen_test_4() {
   let k = 1;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "la", "la.iv.A1.74.op");
}

#[test]
fn unbounded_hibe_auto_gen_test_5() {
   let k = 1;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Ey.hQ", "Ey.hQ.6E.3m.QN");
}

#[test]
fn unbounded_hibe_auto_gen_test_6() {
   let k = 1;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Cw.b0.dW", "Cw.b0.dW.Ji.wR");
}

#[test]
fn unbounded_hibe_auto_gen_test_7() {
   let k = 1;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "iz.RJ.z8.V2", "iz.RJ.z8.V2.eT");
}

#[test]
fn unbounded_hibe_auto_gen_test_8() {
   let k = 1;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "VY.p4.yD.0p.KO", "VY.p4.yD.0p.KO");
}

#[test]
fn unbounded_hibe_auto_gen_test_9() {
   let k = 1;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Hr", "Hr.Vs.uu.kb.ge.k5.WB.mg.dP.kk");
}

#[test]
fn unbounded_hibe_auto_gen_test_10() {
   let k = 1;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "9y.1g", "9y.1g.Q0.6N.IO.hI.91.et.93.z0");
}

#[test]
fn unbounded_hibe_auto_gen_test_11() {
   let k = 1;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "rN.eq.u9.c5.zq", "rN.eq.u9.c5.zq.gg.FJ.VK.ez.w5");
}

#[test]
fn unbounded_hibe_auto_gen_test_12() {
   let k = 1;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "1I.5P.W7.wA.6h.Zk.Sl", "1I.5P.W7.wA.6h.Zk.Sl.aa.Kh.lB");
}

#[test]
fn unbounded_hibe_auto_gen_test_13() {
   let k = 1;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "gu.By.qJ.VD.Ks.IV.j8.Kr", "gu.By.qJ.VD.Ks.IV.j8.Kr.JK.V6");
}

#[test]
fn unbounded_hibe_auto_gen_test_14() {
   let k = 1;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "FD.W3.WX.pe.Ev.jy.f3.I4.z6", "FD.W3.WX.pe.Ev.jy.f3.I4.z6.5J");
}

#[test]
fn unbounded_hibe_auto_gen_test_15() {
   let k = 1;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "vH.kD.Rz.jm.5F.Gj.r0.E0.Vf.Yn", "vH.kD.Rz.jm.5F.Gj.r0.E0.Vf.Yn");
}

#[test]
fn unbounded_hibe_auto_gen_test_16() {
   let k = 1;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "7a", "7a.jw.pm.lq.pA.P0.oz.wR.00.BS.RX.Tx.nO.1u.KQ.x4.Nx.ya.6A.LW.3i.Cy.F1.Hh.PW.tj.1y.6Q.gl.qn.y3.dZ.JG.HU.G3.6o.Kd.FN.wB.eg.n3.oS.wh.qP.FI.qB.hh.yK.Yf.73");
}

#[test]
fn unbounded_hibe_auto_gen_test_17() {
   let k = 1;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "N0.Jg", "N0.Jg.9c.hq.fG.3b.YV.mo.eS.Jo.iR.eA.yL.LL.K4.C4.XM.jr.4Y.3C.0o.fS.My.oE.dW.OY.jt.44.Zu.az.Oy.aW.3k.Iv.uq.Sm.HI.L1.jA.KK.9I.ma.D9.QK.KC.IM.YL.Wo.Io.J7");
}

#[test]
fn unbounded_hibe_auto_gen_test_18() {
   let k = 1;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "J0.92.LW.9H.cf.xI.tc.XS.D1.lI.Ch.Dx", "J0.92.LW.9H.cf.xI.tc.XS.D1.lI.Ch.Dx.Ya.aW.sP.vv.gK.Yb.av.OD.JY.lf.C7.bK.eS.4X.ZD.ET.Kr.s3.Uv.hD.TL.Mh.c5.P7.b6.Q4.7P.AP.WV.Xb.zq.eU.cH.zy.y1.dJ.QS.tl");
}

#[test]
fn unbounded_hibe_auto_gen_test_19() {
   let k = 1;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "6U.eK.yu.Wu.17.ym.3I.A3.o7.3i.3N.sG.tA.Cr.iQ.PR.P2.hF.eh.Pa.O0.YB.KP.1Z.Vg", "6U.eK.yu.Wu.17.ym.3I.A3.o7.3i.3N.sG.tA.Cr.iQ.PR.P2.hF.eh.Pa.O0.YB.KP.1Z.Vg.Ap.kR.Tu.cF.6R.IU.0g.Qf.cZ.Jx.FS.PK.Lk.mT.cG.LD.Ct.sx.Sw.DD.au.up.6f.Ei.E3");
}

#[test]
fn unbounded_hibe_auto_gen_test_20() {
   let k = 1;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Jw.QJ.Ij.jV.L4.LB.kO.DR.2f.fB.fb.XY.sm.k1.9F.bc.5d.RP.Ws.rL.PN.ZL.UK.Ax.03.IA.ul.s9.xP.N8.Nn.WS.LA.nz.y0.20.26", "Jw.QJ.Ij.jV.L4.LB.kO.DR.2f.fB.fb.XY.sm.k1.9F.bc.5d.RP.Ws.rL.PN.ZL.UK.Ax.03.IA.ul.s9.xP.N8.Nn.WS.LA.nz.y0.20.26.lt.EI.SL.pq.xX.wP.wm.ju.TP.lk.Gv.e7.Xb");
}

#[test]
fn unbounded_hibe_auto_gen_test_21() {
   let k = 1;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Df.GO.QQ.Ic.eN.5x.qm.xw.A2.3S.XV.j0.Xi.gC.4p.5p.VA.mx.D2.Jl.UO.DN.EH.fv.xs.UG.QV.i4.Q3.gI.5y.hQ.qP.Wx.r6.2b.97.bL.Oq.UU.w6.xk.N1.8t.AS.ST.dd.Hf", "Df.GO.QQ.Ic.eN.5x.qm.xw.A2.3S.XV.j0.Xi.gC.4p.5p.VA.mx.D2.Jl.UO.DN.EH.fv.xs.UG.QV.i4.Q3.gI.5y.hQ.qP.Wx.r6.2b.97.bL.Oq.UU.w6.xk.N1.8t.AS.ST.dd.Hf.9t.2D");
}

#[test]
fn unbounded_hibe_auto_gen_test_22() {
   let k = 1;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "8c.Am.gQ.ym.bm.09.X6.tl.yY.af.UO.Ja.fO.az.bj.aB.5G.wZ.cc.9z.aY.i2.MH.AK.8H.Y2.jH.ww.MI.Io.Dj.er.EU.Ur.eN.IZ.yx.J0.FD.wH.hR.3i.Mi.vE.dL.oB.fg.0g.pn", "8c.Am.gQ.ym.bm.09.X6.tl.yY.af.UO.Ja.fO.az.bj.aB.5G.wZ.cc.9z.aY.i2.MH.AK.8H.Y2.jH.ww.MI.Io.Dj.er.EU.Ur.eN.IZ.yx.J0.FD.wH.hR.3i.Mi.vE.dL.oB.fg.0g.pn.tu");
}

#[test]
fn unbounded_hibe_auto_gen_test_23() {
   let k = 1;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Gt.Ws.G6.ps.66.r5.4y.2J.WL.sO.G4.XW.zM.Kd.Mv.Nl.nL.B9.cJ.ll.bm.jj.Hf.sI.QC.gY.RI.o5.AC.Em.9Q.zh.Ln.ny.07.H3.4y.lS.mb.KC.kD.Yo.ti.1k.yv.al.na.CU.2X.MM", "Gt.Ws.G6.ps.66.r5.4y.2J.WL.sO.G4.XW.zM.Kd.Mv.Nl.nL.B9.cJ.ll.bm.jj.Hf.sI.QC.gY.RI.o5.AC.Em.9Q.zh.Ln.ny.07.H3.4y.lS.mb.KC.kD.Yo.ti.1k.yv.al.na.CU.2X.MM");
}

#[test]
fn unbounded_hibe_auto_gen_test_24() {
   let k = 1;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "CW", "CW.Qt.oU.lh.gx.mg.nS.e2.P6.vG.q7.ro.BW.B2.AC.HF.Hl.Ur.pG.HP.nc.uv.3j.pN.ac.mx.53.sw.dp.s4.yU.A0.Ec.9m.Z3.12.Jc.Wm.qa.ic.SQ.NJ.ly.fz.8f.aL.fu.WU.N8.8C.JF.hD.II.GB.Ld.df.MF.SH.La.bw.AZ.ED.W9.4J.AK.Wd.Ix.Ya.BK.zQ.eD.Qo.wM.Dm.eV.0Q.Wf.J0.ZS.0K.MD.1K.uv.Px.iv.5y.N6.48.wz.8A.EX.hC.TH.rN.pB.rd.2x.xJ.LG.6a");
}

#[test]
fn unbounded_hibe_auto_gen_test_25() {
   let k = 1;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "0T.Z0", "0T.Z0.in.3O.2Y.Bz.aX.PH.L0.QT.3I.Wn.OO.1d.Tm.08.JE.gT.WA.d0.Od.3R.dz.51.1z.8G.vk.Ay.CD.gj.LG.9Y.xM.KG.d7.GL.ih.xB.OA.X1.Du.uP.Sg.Rs.Qq.Nl.bw.YU.XA.3h.Jv.OT.ru.rF.CM.iu.QE.4H.QV.GE.RN.xD.HO.YI.us.mC.b2.UX.8v.Ei.ul.Xt.8A.9E.dv.PG.gc.Nx.oy.wi.C1.t1.AB.sX.2V.B4.eU.hQ.NM.xM.Wf.7b.m8.gy.Lg.bA.Ga.cm.to.D2");
}

#[test]
fn unbounded_hibe_auto_gen_test_26() {
   let k = 1;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "mW.Rp.XU.93.DE.YG.7x.IF.ou.cr.9U.d8.kw.3e.06.qn.ze.eb.rI.5Y.PI.kk.Gv.rF.kk", "mW.Rp.XU.93.DE.YG.7x.IF.ou.cr.9U.d8.kw.3e.06.qn.ze.eb.rI.5Y.PI.kk.Gv.rF.kk.8E.nt.kB.3O.HU.pc.iN.td.9m.yz.rR.4S.YN.zJ.4i.77.hY.zz.II.KF.iz.0M.AX.Fh.Lt.rW.5a.b9.Hi.4s.Ks.sp.8d.GB.24.8Q.xw.9v.Ea.pt.r6.mm.qZ.Rz.X1.8F.3d.vT.EY.Tw.Fd.Mp.sK.lA.ce.8R.qc.a3.xN.qT.Kw.pq.DK.Bi.L8.ZQ.zZ.hR.hl.vq.Cd.tC.98.e0.7G");
}

#[test]
fn unbounded_hibe_auto_gen_test_27() {
   let k = 1;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Vh.3A.64.ju.74.gj.EX.ZL.iW.LU.7S.5G.lY.A2.R3.Td.nw.pT.Im.jb.Sz.59.Qm.QY.6i.ug.28.AT.Pt.DO.ub.ul.zg.px.4y.fW.Kq.UV.T1.5q.zV.wK.nQ.ig.wE.A0.3y.GE.gu.Ax", "Vh.3A.64.ju.74.gj.EX.ZL.iW.LU.7S.5G.lY.A2.R3.Td.nw.pT.Im.jb.Sz.59.Qm.QY.6i.ug.28.AT.Pt.DO.ub.ul.zg.px.4y.fW.Kq.UV.T1.5q.zV.wK.nQ.ig.wE.A0.3y.GE.gu.Ax.zo.Uk.zp.EE.rx.6A.V8.JH.h0.j0.a2.5Q.aA.jW.bC.Gy.WV.z9.ws.Se.eB.5V.Hw.H8.xG.lW.7D.ev.li.NI.Pg.TX.iy.gy.aj.vv.gu.uh.Qh.Ge.43.tB.Tp.Cl.To.FR.dU.RR.bP.zS");
}

#[test]
fn unbounded_hibe_auto_gen_test_28() {
   let k = 1;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "eG.5A.cf.fK.tw.5g.tQ.di.0t.5C.zu.mt.Uy.fw.QX.VE.g5.V5.US.Tn.EJ.nA.QY.oO.Yt.lm.cL.cy.uu.9b.8X.aY.AS.pu.et.uN.yh.Zt.ij.kC.aR.y4.W8.jF.G6.B8.v9.t8.kr.0v.m2.hf.TY.rc.HD.j8.2f.iz.JS.hB.1I.Bn.Oo.JT.hj.Cw.Uq.a7.Le.2j.DC.M9.Ap.uO.7z", "eG.5A.cf.fK.tw.5g.tQ.di.0t.5C.zu.mt.Uy.fw.QX.VE.g5.V5.US.Tn.EJ.nA.QY.oO.Yt.lm.cL.cy.uu.9b.8X.aY.AS.pu.et.uN.yh.Zt.ij.kC.aR.y4.W8.jF.G6.B8.v9.t8.kr.0v.m2.hf.TY.rc.HD.j8.2f.iz.JS.hB.1I.Bn.Oo.JT.hj.Cw.Uq.a7.Le.2j.DC.M9.Ap.uO.7z.VY.ML.Vg.qU.Gm.re.LQ.iO.pQ.el.L4.6H.iF.dm.UM.me.L5.nU.NZ.WQ.HR.SV.0w.qU.36");
}

#[test]
fn unbounded_hibe_auto_gen_test_29() {
   let k = 1;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Mo.Cn.Jb.GA.Y4.sb.QP.xj.Lh.MN.uo.Fa.P6.BL.3N.Wk.0V.f2.7q.MY.MJ.ej.io.hs.W6.1t.kb.XM.3k.pU.vg.Tm.ir.lm.Z0.56.qY.ac.dD.i8.Da.Jy.Dx.1A.YM.MN.B4.f9.1y.Dx.M8.Dj.pM.6S.sT.DK.wl.ir.Ej.ZY.Ii.Rf.HM.1J.sR.r0.1s.lN.vi.iO.T4.7d.Rz.O6.a7.AX.eD.Uf.Gt.Pe.oW.yg.S0.v0.4k.ef.JK.At.oT.pr.pX.4O.q0.wc.jp.Ws.6C.Pw", "Mo.Cn.Jb.GA.Y4.sb.QP.xj.Lh.MN.uo.Fa.P6.BL.3N.Wk.0V.f2.7q.MY.MJ.ej.io.hs.W6.1t.kb.XM.3k.pU.vg.Tm.ir.lm.Z0.56.qY.ac.dD.i8.Da.Jy.Dx.1A.YM.MN.B4.f9.1y.Dx.M8.Dj.pM.6S.sT.DK.wl.ir.Ej.ZY.Ii.Rf.HM.1J.sR.r0.1s.lN.vi.iO.T4.7d.Rz.O6.a7.AX.eD.Uf.Gt.Pe.oW.yg.S0.v0.4k.ef.JK.At.oT.pr.pX.4O.q0.wc.jp.Ws.6C.Pw.os.x5");
}

#[test]
fn unbounded_hibe_auto_gen_test_30() {
   let k = 1;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "pH.4m.is.Q8.NP.fD.s4.rr.zw.jY.T6.1g.hv.Sw.kL.F9.HQ.QF.AB.Je.Q5.ty.IK.oy.6J.c5.tA.5h.Ez.WL.Tb.Un.0W.vb.CI.r1.gB.pl.So.Mq.ef.29.6Z.4r.J4.nr.x1.bh.Jz.EH.6u.Je.js.2Q.po.Fj.GJ.1K.8N.H7.BO.HF.GX.Jq.VI.qr.9S.HN.kh.vf.07.Kq.XF.F0.og.rk.ef.vH.EU.c0.Dy.MQ.zL.Sa.vM.de.l3.3c.N4.Wa.i0.xT.wL.2i.IL.vU.HV.ia.XQ", "pH.4m.is.Q8.NP.fD.s4.rr.zw.jY.T6.1g.hv.Sw.kL.F9.HQ.QF.AB.Je.Q5.ty.IK.oy.6J.c5.tA.5h.Ez.WL.Tb.Un.0W.vb.CI.r1.gB.pl.So.Mq.ef.29.6Z.4r.J4.nr.x1.bh.Jz.EH.6u.Je.js.2Q.po.Fj.GJ.1K.8N.H7.BO.HF.GX.Jq.VI.qr.9S.HN.kh.vf.07.Kq.XF.F0.og.rk.ef.vH.EU.c0.Dy.MQ.zL.Sa.vM.de.l3.3c.N4.Wa.i0.xT.wL.2i.IL.vU.HV.ia.XQ.Uj");
}

#[test]
fn unbounded_hibe_auto_gen_test_31() {
   let k = 1;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "mP.tw.70.O4.KY.Z7.R6.Or.vD.UU.B5.U8.RV.1x.x8.HF.fy.Nu.b8.IW.iH.C3.eJ.gt.ka.In.Ch.oM.F2.PH.JL.D8.JQ.M0.yh.3d.li.Kf.Hv.a2.ke.Ic.NG.4s.gD.Lt.x1.Ex.9o.Ix.fd.NU.mJ.Tb.Yd.i5.2N.pc.aq.da.W5.Md.WV.sP.pe.tK.AD.Qj.qL.9X.lm.gd.LO.DS.uq.IH.hh.fD.ip.pg.za.gc.gu.Me.JT.aW.E4.ck.ui.T8.vQ.2Q.yN.Rq.xu.g7.gn.g0.5a.TA", "mP.tw.70.O4.KY.Z7.R6.Or.vD.UU.B5.U8.RV.1x.x8.HF.fy.Nu.b8.IW.iH.C3.eJ.gt.ka.In.Ch.oM.F2.PH.JL.D8.JQ.M0.yh.3d.li.Kf.Hv.a2.ke.Ic.NG.4s.gD.Lt.x1.Ex.9o.Ix.fd.NU.mJ.Tb.Yd.i5.2N.pc.aq.da.W5.Md.WV.sP.pe.tK.AD.Qj.qL.9X.lm.gd.LO.DS.uq.IH.hh.fD.ip.pg.za.gc.gu.Me.JT.aW.E4.ck.ui.T8.vQ.2Q.yN.Rq.xu.g7.gn.g0.5a.TA");
}

#[test]
fn unbounded_hibe_auto_gen_test_32() {
   let k = 1;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "do", "do");
}

#[test]
fn unbounded_hibe_auto_gen_test_33() {
   let k = 1;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "cV", "cV.L3");
}

#[test]
fn unbounded_hibe_auto_gen_test_34() {
   let k = 1;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "8R.He", "8R.He");
}

#[test]
fn unbounded_hibe_auto_gen_test_35() {
   let k = 1;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "bF", "bF.73.PW.Fk.0D");
}

#[test]
fn unbounded_hibe_auto_gen_test_36() {
   let k = 1;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "PK.eM", "PK.eM.g2.Sy.2i");
}

#[test]
fn unbounded_hibe_auto_gen_test_37() {
   let k = 1;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "t6.wg.rO", "t6.wg.rO.mG.Bb");
}

#[test]
fn unbounded_hibe_auto_gen_test_38() {
   let k = 1;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "vr.In.c5.Fy", "vr.In.c5.Fy.AN");
}

#[test]
fn unbounded_hibe_auto_gen_test_39() {
   let k = 1;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "cf.sf.rg.qB.0v", "cf.sf.rg.qB.0v");
}

#[test]
fn unbounded_hibe_auto_gen_test_40() {
   let k = 1;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "QA", "QA.Ne.i5.0D.A1.1P.MV.DO.1O.Fw");
}

#[test]
fn unbounded_hibe_auto_gen_test_41() {
   let k = 1;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "4G.co", "4G.co.7d.y2.qp.Ly.6F.x6.Av.Gp");
}

#[test]
fn unbounded_hibe_auto_gen_test_42() {
   let k = 1;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "nc.0R.og.FW.qe", "nc.0R.og.FW.qe.Rg.jf.Ve.qn.7y");
}

#[test]
fn unbounded_hibe_auto_gen_test_43() {
   let k = 1;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "xU.BS.Ts.6V.BM.RA.Qv", "xU.BS.Ts.6V.BM.RA.Qv.PE.Gz.xX");
}

#[test]
fn unbounded_hibe_auto_gen_test_44() {
   let k = 1;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "fp.mE.Ct.L7.89.3e.cr.lm", "fp.mE.Ct.L7.89.3e.cr.lm.oQ.as");
}

#[test]
fn unbounded_hibe_auto_gen_test_45() {
   let k = 1;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Is.sM.6I.Sm.nM.v4.MD.Fd.xK", "Is.sM.6I.Sm.nM.v4.MD.Fd.xK.PG");
}

#[test]
fn unbounded_hibe_auto_gen_test_46() {
   let k = 1;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "xN.ei.Wu.vY.VY.2m.UK.z5.9H.I0", "xN.ei.Wu.vY.VY.2m.UK.z5.9H.I0");
}

#[test]
fn unbounded_hibe_auto_gen_test_47() {
   let k = 1;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "hW", "hW.l4.ni.uy.uZ.uN.p5.tS.ms.bF.2h.yz.xx.XS.VB.X5.Pu.cq.dh.NC.AN.GB.Ak.QO.xe.cg.Ei.F6.X3.ic.sb.3b.N7.2g.jS.Ii.rS.WV.YT.0R.dC.88.p7.md.HV.Of.53.xC.rN.hp");
}

#[test]
fn unbounded_hibe_auto_gen_test_48() {
   let k = 1;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "iB.Vc", "iB.Vc.ij.vE.I4.N3.tR.Xb.5u.yj.01.vV.mG.eN.8T.nI.n1.AV.0Z.3V.Hu.OU.Bv.9g.Ui.Gt.Ei.V1.Jq.Ih.dU.2K.8m.At.FO.Ep.Uu.zU.4o.kf.pq.yo.Bb.u5.fN.wx.Qf.dU.0K.hy");
}

#[test]
fn unbounded_hibe_auto_gen_test_49() {
   let k = 1;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Wz.ff.SU.ch.66.oN.iS.ar.eN.3S.hY.ia", "Wz.ff.SU.ch.66.oN.iS.ar.eN.3S.hY.ia.4f.1c.T3.zu.pZ.px.ru.Vw.zX.8J.2p.2o.pi.uz.VD.vG.sz.6W.bY.9J.wN.zg.ZY.By.Ff.hv.my.bo.6n.yY.Zp.rT.pC.SO.Vb.Ym.KP.3Q");
}

#[test]
fn unbounded_hibe_auto_gen_test_50() {
   let k = 1;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Lw.ap.cl.1m.ae.CU.OB.cj.v4.Zl.kI.6p.fp.Y5.2x.JM.Ya.f1.y7.cs.NE.Gu.gP.iL.WG", "Lw.ap.cl.1m.ae.CU.OB.cj.v4.Zl.kI.6p.fp.Y5.2x.JM.Ya.f1.y7.cs.NE.Gu.gP.iL.WG.xn.1i.Ov.ix.kG.Sh.O4.ka.Cj.up.xd.I9.z2.TH.rf.XO.Tc.wa.GO.8w.01.52.pa.ra.zV");
}

#[test]
fn unbounded_hibe_auto_gen_test_51() {
   let k = 1;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "y7.xr.4H.Hh.1m.uz.Oo.e9.WX.uB.RF.zA.Wo.i5.9n.Ov.BI.yG.2D.PS.I2.LY.lQ.oR.Gh.zS.fJ.Xv.zi.z0.DR.wt.0P.Tc.vs.rJ.d7", "y7.xr.4H.Hh.1m.uz.Oo.e9.WX.uB.RF.zA.Wo.i5.9n.Ov.BI.yG.2D.PS.I2.LY.lQ.oR.Gh.zS.fJ.Xv.zi.z0.DR.wt.0P.Tc.vs.rJ.d7.Wx.kT.QE.UE.g7.Ld.JY.6M.PZ.H1.dC.Ol.ja");
}

#[test]
fn unbounded_hibe_auto_gen_test_52() {
   let k = 1;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "hC.2p.7E.3R.05.U3.Yw.fF.7a.bM.Zs.TC.fU.Kj.JZ.PQ.2A.BS.pE.sL.Cv.MM.aD.bB.Q2.XR.pn.65.N7.g6.81.oe.eH.cI.C0.VE.Bz.jn.Es.wE.DW.iD.pP.ki.YI.U8.2i.Uy", "hC.2p.7E.3R.05.U3.Yw.fF.7a.bM.Zs.TC.fU.Kj.JZ.PQ.2A.BS.pE.sL.Cv.MM.aD.bB.Q2.XR.pn.65.N7.g6.81.oe.eH.cI.C0.VE.Bz.jn.Es.wE.DW.iD.pP.ki.YI.U8.2i.Uy.LZ.MF");
}

#[test]
fn unbounded_hibe_auto_gen_test_53() {
   let k = 1;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "IQ.AG.E7.em.Zc.6O.tl.Nd.uG.LP.cK.EA.Nb.9a.nt.qW.XZ.I0.dV.4E.zX.on.Rs.VL.5t.LD.cK.rZ.SP.uJ.Xf.Ox.qo.HP.wB.zp.tM.oy.Gm.Rw.N7.FI.Ua.Gw.rv.0b.8N.au.HZ", "IQ.AG.E7.em.Zc.6O.tl.Nd.uG.LP.cK.EA.Nb.9a.nt.qW.XZ.I0.dV.4E.zX.on.Rs.VL.5t.LD.cK.rZ.SP.uJ.Xf.Ox.qo.HP.wB.zp.tM.oy.Gm.Rw.N7.FI.Ua.Gw.rv.0b.8N.au.HZ.XT");
}

#[test]
fn unbounded_hibe_auto_gen_test_54() {
   let k = 1;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "kN.ls.4Z.No.wh.rg.Kj.BT.MI.yN.kG.bw.RJ.EN.VS.Gj.mV.SZ.Iq.N1.J0.Vn.lJ.LN.hT.R0.Pp.BG.ZH.kA.IX.U9.3y.hd.dK.1w.ZD.Vm.oD.sY.R6.ZP.zN.45.HG.8A.wc.5s.fp.m9", "kN.ls.4Z.No.wh.rg.Kj.BT.MI.yN.kG.bw.RJ.EN.VS.Gj.mV.SZ.Iq.N1.J0.Vn.lJ.LN.hT.R0.Pp.BG.ZH.kA.IX.U9.3y.hd.dK.1w.ZD.Vm.oD.sY.R6.ZP.zN.45.HG.8A.wc.5s.fp.m9");
}

#[test]
fn unbounded_hibe_auto_gen_test_55() {
   let k = 1;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Fw", "Fw.ua.Xt.Wj.TG.hM.9Y.7E.dk.Fz.7b.rC.ku.BH.m0.Dj.8i.RO.vE.3M.o6.iF.AJ.PG.ef.pe.NR.ZU.ED.v5.Zf.Sy.qR.H1.Os.Xn.7x.42.Ng.EU.cy.3J.ra.gr.Wf.Hg.jW.Hu.74.9E.1Q.v0.g8.aF.z2.Pp.J5.mN.0d.2e.cz.RK.Ek.Ki.Bg.ps.JD.LR.Wk.WQ.cN.ZK.3A.cv.8B.9K.rw.q8.5Y.Yl.fX.F4.ha.67.z1.Wx.e4.gF.Zg.BL.i8.Ry.za.8H.6k.GI.qg.Sz.un.Im");
}

#[test]
fn unbounded_hibe_auto_gen_test_56() {
   let k = 1;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "t9.Jv", "t9.Jv.RX.LI.tB.mV.L9.lo.OD.gN.WE.Ou.UB.ZU.vc.ll.qC.Fv.gW.t9.xl.LF.tN.Hb.xp.54.Dq.Fq.fD.gO.yP.ID.tg.Bw.kZ.kd.0b.QL.4l.ar.cy.PJ.ZT.tZ.5K.Du.rn.Df.cN.bM.m7.PZ.0g.m0.M8.7C.gT.jA.hd.ND.Zz.oZ.DX.uL.bO.oq.5G.53.Dt.W3.2L.nH.Q9.Aj.ay.3g.R6.GS.er.ll.9C.wt.yw.sO.gZ.rB.8S.6E.mE.1h.3G.w6.3G.pO.fU.1B.aK.kw.1n.5w");
}

#[test]
fn unbounded_hibe_auto_gen_test_57() {
   let k = 1;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "8n.xM.Zo.xh.GN.Lz.z2.5T.CN.LG.zO.gm.Mx.lj.Wz.jA.GJ.QV.4H.eS.SB.jn.JJ.X2.ar", "8n.xM.Zo.xh.GN.Lz.z2.5T.CN.LG.zO.gm.Mx.lj.Wz.jA.GJ.QV.4H.eS.SB.jn.JJ.X2.ar.Kl.cB.wg.Rt.dY.vY.Fz.pR.ov.GJ.mq.Zu.z3.5u.hk.f5.aG.om.Xs.Wl.jg.gN.hf.p1.zT.0c.T0.wH.mo.DF.Nf.UG.rP.x3.D8.b0.rE.O6.H5.jp.W6.n8.jc.wm.8M.xP.B3.Nu.St.sS.UC.6E.CZ.Uf.2y.mQ.aH.rO.YH.BO.sH.n7.LK.oR.5k.jR.K1.I5.6r.SX.n4.HH.kl.y7.d4");
}

#[test]
fn unbounded_hibe_auto_gen_test_58() {
   let k = 1;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "9P.Ji.RN.e6.iu.c0.1g.kD.qb.c2.zy.Hs.W8.Tw.PR.vI.WF.hE.4E.dc.uP.qn.tD.dz.sZ.Oa.l7.P0.Sd.sL.oK.hE.Y8.D4.WJ.Q4.RD.Y4.Qq.S0.gC.aB.G9.oL.sg.nT.ZI.YE.qK.Ld", "9P.Ji.RN.e6.iu.c0.1g.kD.qb.c2.zy.Hs.W8.Tw.PR.vI.WF.hE.4E.dc.uP.qn.tD.dz.sZ.Oa.l7.P0.Sd.sL.oK.hE.Y8.D4.WJ.Q4.RD.Y4.Qq.S0.gC.aB.G9.oL.sg.nT.ZI.YE.qK.Ld.lA.bE.gn.4m.Ii.Jw.ZS.NO.0D.e0.p1.zj.yY.xz.Y7.ev.8a.Pu.ZL.5M.wi.z6.hd.Oa.zr.Ff.bz.g1.yM.eq.h1.bp.O3.73.9c.pV.4m.G0.jf.uH.fJ.sV.7X.5i.aP.0Q.sw.XN.Yw.os");
}

#[test]
fn unbounded_hibe_auto_gen_test_59() {
   let k = 1;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "WX.xD.KU.Fn.Hx.b6.Re.X9.KH.q1.dO.nq.Gl.3c.5l.R7.UI.en.hl.Y5.9W.EO.z7.uA.TC.R6.qF.QJ.be.wH.W7.lg.F3.0C.dL.nF.4i.YF.jM.u4.2k.4c.I1.vc.G0.0j.cz.2S.93.Rh.Ne.Gu.Wg.QE.jx.I0.s6.g5.AK.EU.vv.6r.5V.PA.3x.l8.HZ.aQ.qj.92.JD.ZC.lg.Fn.1U", "WX.xD.KU.Fn.Hx.b6.Re.X9.KH.q1.dO.nq.Gl.3c.5l.R7.UI.en.hl.Y5.9W.EO.z7.uA.TC.R6.qF.QJ.be.wH.W7.lg.F3.0C.dL.nF.4i.YF.jM.u4.2k.4c.I1.vc.G0.0j.cz.2S.93.Rh.Ne.Gu.Wg.QE.jx.I0.s6.g5.AK.EU.vv.6r.5V.PA.3x.l8.HZ.aQ.qj.92.JD.ZC.lg.Fn.1U.Pw.UT.kS.By.fx.WA.Oe.iD.v7.eJ.7q.P1.Q6.O0.e4.6z.H5.Vb.LL.Xj.bF.pA.wO.QW.SL");
}

#[test]
fn unbounded_hibe_auto_gen_test_60() {
   let k = 1;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "zC.q0.WM.Ry.jP.fV.bH.CU.EA.BP.zJ.f4.IC.9t.lN.fd.5G.Lo.8h.oy.DN.ad.R1.SA.wK.c7.2h.0g.e2.Lq.ma.wn.ar.Bk.gs.sY.zJ.g2.2w.kp.HU.3l.ON.ov.08.7q.Rm.Nk.4a.ko.DX.bJ.43.Zv.h4.Y0.Gf.BD.R6.WB.3F.wM.kc.dc.zd.3d.ol.Ra.sz.OH.41.vb.m2.st.sy.Si.C3.BC.92.Sp.2b.iY.Cv.9H.gF.BY.V9.a0.Rd.f2.cn.65.4f.x3.je.uF.Ll.K6", "zC.q0.WM.Ry.jP.fV.bH.CU.EA.BP.zJ.f4.IC.9t.lN.fd.5G.Lo.8h.oy.DN.ad.R1.SA.wK.c7.2h.0g.e2.Lq.ma.wn.ar.Bk.gs.sY.zJ.g2.2w.kp.HU.3l.ON.ov.08.7q.Rm.Nk.4a.ko.DX.bJ.43.Zv.h4.Y0.Gf.BD.R6.WB.3F.wM.kc.dc.zd.3d.ol.Ra.sz.OH.41.vb.m2.st.sy.Si.C3.BC.92.Sp.2b.iY.Cv.9H.gF.BY.V9.a0.Rd.f2.cn.65.4f.x3.je.uF.Ll.K6.4n.ra");
}

#[test]
fn unbounded_hibe_auto_gen_test_61() {
   let k = 1;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "vA.0I.bn.tf.Yq.Bf.b7.QU.ez.Sf.BO.m1.dN.2P.SR.Zp.aE.3Q.bM.Pa.Qi.YM.iB.HO.UC.Mo.Y8.Vq.IB.p8.HE.H0.wV.xK.3D.MD.TM.0g.RG.AM.m9.4T.24.jz.kx.rW.Pk.9B.oP.Px.ww.s2.Vm.jP.pk.SB.XE.Eg.yY.zV.UV.42.HD.Mg.5F.Pm.X4.6B.gh.pc.7r.8u.6t.T8.sh.Ap.UM.Re.qd.Ls.gr.BK.wi.v9.X3.6F.Re.fE.4U.HV.iK.gL.17.N4.Zq.eV.Wa.Pr.nV", "vA.0I.bn.tf.Yq.Bf.b7.QU.ez.Sf.BO.m1.dN.2P.SR.Zp.aE.3Q.bM.Pa.Qi.YM.iB.HO.UC.Mo.Y8.Vq.IB.p8.HE.H0.wV.xK.3D.MD.TM.0g.RG.AM.m9.4T.24.jz.kx.rW.Pk.9B.oP.Px.ww.s2.Vm.jP.pk.SB.XE.Eg.yY.zV.UV.42.HD.Mg.5F.Pm.X4.6B.gh.pc.7r.8u.6t.T8.sh.Ap.UM.Re.qd.Ls.gr.BK.wi.v9.X3.6F.Re.fE.4U.HV.iK.gL.17.N4.Zq.eV.Wa.Pr.nV.hO");
}

#[test]
fn unbounded_hibe_auto_gen_test_62() {
   let k = 1;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "vr.MF.kg.m8.Sx.a8.MI.if.zr.4N.k3.E9.Eq.CG.YB.Bf.2N.pt.Go.rK.lW.Qr.s7.2Q.lU.H1.EW.UX.3T.n2.jm.xU.VZ.cj.hr.Ba.dS.Jc.bL.93.wP.Jd.eg.j0.ow.uW.k2.fr.s4.i3.yk.Y9.Ev.SD.Xw.db.pc.sq.sP.Ka.gx.s1.ki.TH.F2.gg.8B.So.cZ.0A.Y8.h9.YU.vR.Ia.HL.nt.5k.qX.7H.l1.kB.va.5A.lT.zW.v0.gP.qp.DR.Z5.73.p9.YR.05.ii.wQ.JC.ff.d8", "vr.MF.kg.m8.Sx.a8.MI.if.zr.4N.k3.E9.Eq.CG.YB.Bf.2N.pt.Go.rK.lW.Qr.s7.2Q.lU.H1.EW.UX.3T.n2.jm.xU.VZ.cj.hr.Ba.dS.Jc.bL.93.wP.Jd.eg.j0.ow.uW.k2.fr.s4.i3.yk.Y9.Ev.SD.Xw.db.pc.sq.sP.Ka.gx.s1.ki.TH.F2.gg.8B.So.cZ.0A.Y8.h9.YU.vR.Ia.HL.nt.5k.qX.7H.l1.kB.va.5A.lT.zW.v0.gP.qp.DR.Z5.73.p9.YR.05.ii.wQ.JC.ff.d8");
}

#[test]
fn unbounded_hibe_auto_gen_test_63() {
   let k = 1;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "W1", "W1");
}

#[test]
fn unbounded_hibe_auto_gen_test_64() {
   let k = 1;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "NM", "NM.jD");
}

#[test]
fn unbounded_hibe_auto_gen_test_65() {
   let k = 1;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "7Y.qq", "7Y.qq");
}

#[test]
fn unbounded_hibe_auto_gen_test_66() {
   let k = 1;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "nu", "nu.sZ.RC.dP.hf");
}

#[test]
fn unbounded_hibe_auto_gen_test_67() {
   let k = 1;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "lD.4v", "lD.4v.wU.9x.Nr");
}

#[test]
fn unbounded_hibe_auto_gen_test_68() {
   let k = 1;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "f8.jp.mp", "f8.jp.mp.NM.Hl");
}

#[test]
fn unbounded_hibe_auto_gen_test_69() {
   let k = 1;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "M7.Bl.Xt.b7", "M7.Bl.Xt.b7.hU");
}

#[test]
fn unbounded_hibe_auto_gen_test_70() {
   let k = 1;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Ax.AL.z8.nV.xR", "Ax.AL.z8.nV.xR");
}

#[test]
fn unbounded_hibe_auto_gen_test_71() {
   let k = 1;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "3Y", "3Y.m7.rt.tJ.8u.sS.nm.bW.dF.LR");
}

#[test]
fn unbounded_hibe_auto_gen_test_72() {
   let k = 1;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "T7.eQ", "T7.eQ.9z.92.Yc.Y4.vH.5u.fd.eb");
}

#[test]
fn unbounded_hibe_auto_gen_test_73() {
   let k = 1;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "6J.ut.G2.Yn.xH", "6J.ut.G2.Yn.xH.HH.kr.lW.sW.8o");
}

#[test]
fn unbounded_hibe_auto_gen_test_74() {
   let k = 1;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Co.7A.JG.nf.cS.OX.nA", "Co.7A.JG.nf.cS.OX.nA.r3.SX.lE");
}

#[test]
fn unbounded_hibe_auto_gen_test_75() {
   let k = 1;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "3z.TB.Qo.Ww.Yq.tG.iU.dv", "3z.TB.Qo.Ww.Yq.tG.iU.dv.wa.E6");
}

#[test]
fn unbounded_hibe_auto_gen_test_76() {
   let k = 1;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "2Z.nq.V2.YU.sV.IT.f0.DA.sF", "2Z.nq.V2.YU.sV.IT.f0.DA.sF.m2");
}

#[test]
fn unbounded_hibe_auto_gen_test_77() {
   let k = 1;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "ow.L4.EV.FI.pn.kW.jK.lQ.KR.PQ", "ow.L4.EV.FI.pn.kW.jK.lQ.KR.PQ");
}

#[test]
fn unbounded_hibe_auto_gen_test_78() {
   let k = 1;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "vQ", "vQ.4h.eJ.Vh.Bx.YV.z3.cF.Jt.gc.4z.V4.QK.F0.L6.jn.dc.A7.HY.EB.52.3j.lv.l2.s3.NG.ZL.Hn.n8.H1.KM.4f.cQ.GU.lN.ZG.A6.Oq.rD.n5.2S.03.I5.Gp.jv.q9.qV.w4.1i.IW");
}

#[test]
fn unbounded_hibe_auto_gen_test_79() {
   let k = 1;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "S7.C2", "S7.C2.PY.10.a0.5D.l3.Si.m3.CY.Xt.Vu.VN.s5.6D.GI.8S.HZ.gv.I5.cu.JI.Vi.R8.NE.GW.ah.Ep.xa.90.TN.an.zP.pw.NH.WS.P7.oV.J2.QJ.CY.db.DZ.OU.3e.OZ.si.Up.no.T3");
}

#[test]
fn unbounded_hibe_auto_gen_test_80() {
   let k = 1;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "8d.8S.AH.dQ.zg.vP.cN.OU.fE.SH.SY.cP", "8d.8S.AH.dQ.zg.vP.cN.OU.fE.SH.SY.cP.6O.OX.Dt.vN.Df.Wo.zi.x9.eE.Pg.XE.BN.FZ.lA.aD.dT.cg.vg.gD.El.gR.Vn.Oh.e1.nb.Pw.Qw.M3.oO.Kn.VX.uc.p7.Uu.cJ.sO.fu.SE");
}

#[test]
fn unbounded_hibe_auto_gen_test_81() {
   let k = 1;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "45.N8.As.Bv.3J.Hh.O7.Fs.pe.3j.ia.Oc.Jq.i6.kV.qz.Sg.CU.g0.rL.kd.pP.bz.ez.kn", "45.N8.As.Bv.3J.Hh.O7.Fs.pe.3j.ia.Oc.Jq.i6.kV.qz.Sg.CU.g0.rL.kd.pP.bz.ez.kn.Xt.xm.jB.1t.Y6.8B.RX.27.sC.qU.l7.EB.Sb.ej.iI.wT.JM.1i.v1.fU.Ay.TV.96.Ol.HL");
}

#[test]
fn unbounded_hibe_auto_gen_test_82() {
   let k = 1;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "97.i6.4O.BA.i2.Zl.5C.b3.AO.Wx.NK.T0.es.a2.bs.7S.Se.Ol.kY.sK.9i.nV.hc.Km.rc.LF.x4.3r.nJ.7h.F3.FH.oP.gO.OA.G1.fA", "97.i6.4O.BA.i2.Zl.5C.b3.AO.Wx.NK.T0.es.a2.bs.7S.Se.Ol.kY.sK.9i.nV.hc.Km.rc.LF.x4.3r.nJ.7h.F3.FH.oP.gO.OA.G1.fA.zA.w9.e0.r0.rJ.0a.ga.Bu.AZ.cT.Or.cZ.eI");
}

#[test]
fn unbounded_hibe_auto_gen_test_83() {
   let k = 1;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "8t.5B.Si.gL.u8.W7.HF.jM.mz.qs.jk.TE.06.qc.lD.rJ.f5.lR.Yo.fU.N2.xy.mw.3n.f8.eS.98.WA.vw.UQ.Nb.SP.mu.Wq.TA.Ru.a0.5W.3c.uU.e5.f0.lq.4d.tn.Pm.GB.7m", "8t.5B.Si.gL.u8.W7.HF.jM.mz.qs.jk.TE.06.qc.lD.rJ.f5.lR.Yo.fU.N2.xy.mw.3n.f8.eS.98.WA.vw.UQ.Nb.SP.mu.Wq.TA.Ru.a0.5W.3c.uU.e5.f0.lq.4d.tn.Pm.GB.7m.tX.4w");
}

#[test]
fn unbounded_hibe_auto_gen_test_84() {
   let k = 1;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "gB.qx.e9.k2.nb.r7.CZ.4q.8H.sN.Pv.9R.Jl.q2.fC.th.kl.cE.uJ.bl.EV.jj.JI.c3.jO.1h.si.FH.SN.Ce.nD.EX.OD.Ik.l5.YF.OK.sf.uK.M3.F1.3v.xF.rk.UF.d3.Mm.FK.9H", "gB.qx.e9.k2.nb.r7.CZ.4q.8H.sN.Pv.9R.Jl.q2.fC.th.kl.cE.uJ.bl.EV.jj.JI.c3.jO.1h.si.FH.SN.Ce.nD.EX.OD.Ik.l5.YF.OK.sf.uK.M3.F1.3v.xF.rk.UF.d3.Mm.FK.9H.ri");
}

#[test]
fn unbounded_hibe_auto_gen_test_85() {
   let k = 1;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "TB.10.eq.qG.Bl.ff.uw.eQ.OL.0J.8T.6K.FJ.xD.hE.ZW.2n.AV.cM.Cu.pg.8E.kW.ju.LZ.7c.mW.f8.w7.K3.wP.eA.p2.63.9V.jb.Kc.01.H8.Zj.zO.Fg.cj.M5.Q9.3L.Da.JQ.ME.pN", "TB.10.eq.qG.Bl.ff.uw.eQ.OL.0J.8T.6K.FJ.xD.hE.ZW.2n.AV.cM.Cu.pg.8E.kW.ju.LZ.7c.mW.f8.w7.K3.wP.eA.p2.63.9V.jb.Kc.01.H8.Zj.zO.Fg.cj.M5.Q9.3L.Da.JQ.ME.pN");
}

#[test]
fn unbounded_hibe_auto_gen_test_86() {
   let k = 1;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "A1", "A1.uB.u8.mD.fd.IE.WE.s6.jq.8a.TJ.4x.y9.0c.1e.jF.Se.hb.g6.DZ.8W.R7.pz.nX.dH.1Z.TW.I6.CR.Xf.b6.kl.1E.zg.yn.nf.ph.RV.uV.Dv.IJ.TM.RB.CQ.E4.ZI.Np.qe.ja.Mz.9O.dd.sV.hq.ms.T2.T4.T9.xv.f8.Gj.Jm.NP.ZI.k1.ad.d5.z1.WW.t8.vO.2H.MU.G3.Qs.OG.Kf.vP.Jl.F0.K3.qw.Nb.ya.0V.cL.0v.qV.hy.Qe.Cx.ky.r5.Mj.Pz.ll.L8.ks.xE.Oo");
}

#[test]
fn unbounded_hibe_auto_gen_test_87() {
   let k = 1;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "QU.MO", "QU.MO.LS.Zh.Wj.IB.vJ.sj.8j.rc.FC.Fn.O7.P4.8k.Qn.Od.SJ.Dc.wf.Kp.bo.7o.FU.Ij.tf.ts.8t.vT.Fy.Xd.fv.nE.VM.2h.Xi.LW.bJ.no.ps.ez.KU.ga.Ki.p7.hV.qk.bs.jo.fX.5E.Oe.Np.6T.Ht.to.GT.j2.OD.mP.JO.5x.jH.Mf.rn.g6.5K.ls.hV.3g.A9.Ur.HL.1u.7x.R4.oC.cg.kY.74.M3.m8.F5.jC.lP.5L.Ai.KF.pE.7H.yO.4D.ku.1R.om.mx.Xa.XA.vS.Lz");
}

#[test]
fn unbounded_hibe_auto_gen_test_88() {
   let k = 1;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "AS.u2.6k.9a.Vx.NW.Nk.IK.KV.h7.fj.Dc.Td.9O.bl.sz.FP.OO.6t.EN.YQ.xP.IX.aO.Vt", "AS.u2.6k.9a.Vx.NW.Nk.IK.KV.h7.fj.Dc.Td.9O.bl.sz.FP.OO.6t.EN.YQ.xP.IX.aO.Vt.Ep.2j.PJ.ea.jh.o1.X9.I3.ao.zE.s8.Vn.s3.zI.dv.BV.Sp.rN.bA.1O.6a.pw.gD.Sh.YT.Fj.wG.cR.SK.HC.jr.NE.z6.Sh.Pk.xo.8G.Sh.NS.f3.DS.5s.jM.fH.T6.Ix.zz.9K.9e.lQ.Y6.Ml.17.zz.aj.ba.Xp.8l.yF.oN.Hd.bI.WI.Oq.YA.WC.c4.6h.w8.pK.Rh.mM.Vj.ze.cS");
}

#[test]
fn unbounded_hibe_auto_gen_test_89() {
   let k = 1;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "z9.Mc.N6.yi.KY.5p.hk.N3.tJ.BG.pn.4v.aL.kL.S8.Rn.RL.ee.Ta.TI.xB.CO.Pc.Wf.3H.3j.p4.Mt.Hp.eV.9T.AB.hW.8g.nh.B1.4Q.FZ.yQ.kl.8c.Qg.FR.kl.1c.FF.8G.EH.gB.gg", "z9.Mc.N6.yi.KY.5p.hk.N3.tJ.BG.pn.4v.aL.kL.S8.Rn.RL.ee.Ta.TI.xB.CO.Pc.Wf.3H.3j.p4.Mt.Hp.eV.9T.AB.hW.8g.nh.B1.4Q.FZ.yQ.kl.8c.Qg.FR.kl.1c.FF.8G.EH.gB.gg.AJ.Iv.HK.ii.Zv.Es.BR.J6.2I.8S.yb.FX.CG.DW.c0.t8.9B.VJ.hY.iO.Uc.U8.RB.tk.3g.dh.2Z.wt.ug.qu.aN.6J.4I.mG.uG.B5.Dg.SE.PI.xb.sd.ev.8B.YU.5Z.xd.pK.EY.cI.gj");
}

#[test]
fn unbounded_hibe_auto_gen_test_90() {
   let k = 1;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Z3.nq.BD.xa.ob.9K.f0.ZH.rP.Gx.QZ.LL.yE.Dn.Ir.gE.Ef.y9.tO.UF.qD.un.6I.yn.RC.V8.KW.9G.z9.wZ.RT.N6.UH.Ed.4G.TB.cD.26.g9.zc.Oc.6p.6e.Mm.2F.86.Pw.82.u7.UZ.cv.6R.ps.Y2.Ix.Jo.lf.g0.bj.1s.qo.7D.m5.zj.nf.f6.YX.sp.Fn.Dl.BF.WU.Rf.Hm.uF", "Z3.nq.BD.xa.ob.9K.f0.ZH.rP.Gx.QZ.LL.yE.Dn.Ir.gE.Ef.y9.tO.UF.qD.un.6I.yn.RC.V8.KW.9G.z9.wZ.RT.N6.UH.Ed.4G.TB.cD.26.g9.zc.Oc.6p.6e.Mm.2F.86.Pw.82.u7.UZ.cv.6R.ps.Y2.Ix.Jo.lf.g0.bj.1s.qo.7D.m5.zj.nf.f6.YX.sp.Fn.Dl.BF.WU.Rf.Hm.uF.Bo.iC.9f.3L.Dw.5I.P4.OI.wZ.hs.1l.gL.FV.4P.qS.c0.2a.vM.Dx.CV.nK.L0.KV.Hg.Au");
}

#[test]
fn unbounded_hibe_auto_gen_test_91() {
   let k = 1;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "hL.Fc.kL.Ya.kA.kQ.Mv.4K.67.qw.jc.fA.iv.Lk.gm.Ag.Lp.5B.ki.7S.Aq.dc.sq.JF.MJ.9z.vm.8h.fR.mP.8R.UY.4d.jo.7U.HW.zF.xp.ep.Ue.lR.nn.e6.CJ.lv.gM.cY.8B.Cx.WC.nh.he.ny.Vj.Wk.JU.LF.L7.pT.eX.G8.qX.3Y.9v.Ov.Kb.Xw.e9.eL.x8.ba.8X.ul.Zm.vk.Cr.CL.7x.9o.nT.XV.JD.gl.3V.N8.Me.bf.jK.fV.W0.UX.mv.Ab.vG.xE.oW.uE.D9", "hL.Fc.kL.Ya.kA.kQ.Mv.4K.67.qw.jc.fA.iv.Lk.gm.Ag.Lp.5B.ki.7S.Aq.dc.sq.JF.MJ.9z.vm.8h.fR.mP.8R.UY.4d.jo.7U.HW.zF.xp.ep.Ue.lR.nn.e6.CJ.lv.gM.cY.8B.Cx.WC.nh.he.ny.Vj.Wk.JU.LF.L7.pT.eX.G8.qX.3Y.9v.Ov.Kb.Xw.e9.eL.x8.ba.8X.ul.Zm.vk.Cr.CL.7x.9o.nT.XV.JD.gl.3V.N8.Me.bf.jK.fV.W0.UX.mv.Ab.vG.xE.oW.uE.D9.Mu.RP");
}

#[test]
fn unbounded_hibe_auto_gen_test_92() {
   let k = 1;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "ol.xL.rH.mc.mJ.zB.Cr.Jd.vf.Oh.bj.lq.4z.GO.W9.wl.Xf.Wa.8K.D0.2L.P4.lr.p8.uA.qO.mM.RG.XV.k2.kS.00.fA.YW.3P.CA.dl.Uy.wL.gF.S3.YO.G8.nh.bO.vf.cE.Qk.rY.qW.M0.Y9.ye.Bh.b3.hv.pu.D6.c3.Qj.if.uv.Db.vY.MJ.5D.8F.DS.ZR.6T.lU.lx.Mm.FO.cd.Zc.do.A8.tj.jP.n3.lj.PY.i2.dN.rm.TC.zQ.DF.qM.RB.vU.EG.98.Ui.Oc.WX.lv.yc", "ol.xL.rH.mc.mJ.zB.Cr.Jd.vf.Oh.bj.lq.4z.GO.W9.wl.Xf.Wa.8K.D0.2L.P4.lr.p8.uA.qO.mM.RG.XV.k2.kS.00.fA.YW.3P.CA.dl.Uy.wL.gF.S3.YO.G8.nh.bO.vf.cE.Qk.rY.qW.M0.Y9.ye.Bh.b3.hv.pu.D6.c3.Qj.if.uv.Db.vY.MJ.5D.8F.DS.ZR.6T.lU.lx.Mm.FO.cd.Zc.do.A8.tj.jP.n3.lj.PY.i2.dN.rm.TC.zQ.DF.qM.RB.vU.EG.98.Ui.Oc.WX.lv.yc.CB");
}

#[test]
fn unbounded_hibe_auto_gen_test_93() {
   let k = 1;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "E1.Jv.Nk.kl.eX.OR.KA.30.U1.hV.JR.WH.t3.OZ.kz.uL.Vq.wr.3v.14.jL.vo.fq.MF.e8.sy.5p.0m.ZJ.o5.cE.Fn.vJ.Yi.Hk.9W.CJ.JS.2T.FS.9o.5e.hq.bj.M1.Tu.rG.aO.iG.tV.Ls.cQ.n6.MX.t6.Dy.7C.WH.f4.05.cD.0P.6U.5V.Qx.iv.fg.nL.gB.rk.Dw.Dq.B9.V0.b7.lr.sJ.da.1S.Mn.ht.V1.cd.KS.dg.Us.WB.fx.ST.Tk.SJ.PM.5F.Oo.bq.rc.8y.oo.Fu.ax", "E1.Jv.Nk.kl.eX.OR.KA.30.U1.hV.JR.WH.t3.OZ.kz.uL.Vq.wr.3v.14.jL.vo.fq.MF.e8.sy.5p.0m.ZJ.o5.cE.Fn.vJ.Yi.Hk.9W.CJ.JS.2T.FS.9o.5e.hq.bj.M1.Tu.rG.aO.iG.tV.Ls.cQ.n6.MX.t6.Dy.7C.WH.f4.05.cD.0P.6U.5V.Qx.iv.fg.nL.gB.rk.Dw.Dq.B9.V0.b7.lr.sJ.da.1S.Mn.ht.V1.cd.KS.dg.Us.WB.fx.ST.Tk.SJ.PM.5F.Oo.bq.rc.8y.oo.Fu.ax");
}

#[test]
fn unbounded_hibe_auto_gen_test_94() {
   let k = 1;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "kF", "kF");
}

#[test]
fn unbounded_hibe_auto_gen_test_95() {
   let k = 1;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "fJ", "fJ.x7");
}

#[test]
fn unbounded_hibe_auto_gen_test_96() {
   let k = 1;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "v0.23", "v0.23");
}

#[test]
fn unbounded_hibe_auto_gen_test_97() {
   let k = 1;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "t8", "t8.bt.Vq.tO.pN");
}

#[test]
fn unbounded_hibe_auto_gen_test_98() {
   let k = 1;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "pk.T7", "pk.T7.d9.Ip.R9");
}

#[test]
fn unbounded_hibe_auto_gen_test_99() {
   let k = 1;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "IN.lH.AP", "IN.lH.AP.0Z.h6");
}

#[test]
fn unbounded_hibe_auto_gen_test_100() {
   let k = 1;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Yd.8K.eC.RQ", "Yd.8K.eC.RQ.sp");
}

#[test]
fn unbounded_hibe_auto_gen_test_101() {
   let k = 1;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "am.xn.RG.6t.RD", "am.xn.RG.6t.RD");
}

#[test]
fn unbounded_hibe_auto_gen_test_102() {
   let k = 1;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "cC", "cC.hQ.IJ.gB.Gv.Uq.Vi.O4.UP.1k");
}

#[test]
fn unbounded_hibe_auto_gen_test_103() {
   let k = 1;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "qf.eM", "qf.eM.zH.QN.CW.dG.u5.5c.KW.vi");
}

#[test]
fn unbounded_hibe_auto_gen_test_104() {
   let k = 1;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "jJ.vl.AD.TZ.6r", "jJ.vl.AD.TZ.6r.8I.Bs.1n.Bo.qP");
}

#[test]
fn unbounded_hibe_auto_gen_test_105() {
   let k = 1;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Ec.AG.HJ.9J.nC.xn.xW", "Ec.AG.HJ.9J.nC.xn.xW.5c.Z9.5g");
}

#[test]
fn unbounded_hibe_auto_gen_test_106() {
   let k = 1;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Pl.3y.Ah.YL.0U.vO.Eu.Xb", "Pl.3y.Ah.YL.0U.vO.Eu.Xb.fU.fG");
}

#[test]
fn unbounded_hibe_auto_gen_test_107() {
   let k = 1;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Y5.D7.KB.nx.Od.gh.mC.0V.mh", "Y5.D7.KB.nx.Od.gh.mC.0V.mh.VN");
}

#[test]
fn unbounded_hibe_auto_gen_test_108() {
   let k = 1;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "VP.g5.SG.dM.Xs.Gh.Dw.lS.u6.a8", "VP.g5.SG.dM.Xs.Gh.Dw.lS.u6.a8");
}

#[test]
fn unbounded_hibe_auto_gen_test_109() {
   let k = 1;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "0G", "0G.L9.ej.fx.KI.lR.nk.PH.l9.c0.kL.If.ku.an.8H.GT.CN.CO.G2.87.4a.Ga.Nv.E6.CX.XH.XE.W5.hi.2l.r1.gL.MC.b7.EP.xN.hd.2i.gj.L9.zK.EA.yZ.pk.ba.uK.tB.Fj.X0.hO");
}

#[test]
fn unbounded_hibe_auto_gen_test_110() {
   let k = 1;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "N7.xM", "N7.xM.12.Rh.CZ.cz.Js.yY.lI.Qo.9y.Wd.4d.4d.zh.Js.aY.AG.rL.i5.d4.Lz.OJ.rq.po.u7.be.3S.YL.mt.8M.JV.zq.xH.nm.WQ.Vg.ii.JG.NL.BR.yF.i5.uE.bm.rp.hA.yv.HM.0l");
}

#[test]
fn unbounded_hibe_auto_gen_test_111() {
   let k = 1;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "xw.TB.QF.VK.iJ.wh.Ur.n9.Et.LD.5C.vp", "xw.TB.QF.VK.iJ.wh.Ur.n9.Et.LD.5C.vp.y3.nJ.HJ.NP.Gu.4h.UK.4z.x0.8S.t5.q4.Q8.XH.8i.Me.um.Le.Pd.Bs.nv.hq.RB.sT.wz.kw.2S.nY.fG.fg.6F.5I.rK.WG.2X.RH.wc.ex");
}

#[test]
fn unbounded_hibe_auto_gen_test_112() {
   let k = 1;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "q7.2s.JZ.63.4D.6q.aB.Vj.wR.CJ.f6.uW.AL.CC.a6.8g.Lp.LJ.ZW.Gj.dA.Qp.9l.6U.bT", "q7.2s.JZ.63.4D.6q.aB.Vj.wR.CJ.f6.uW.AL.CC.a6.8g.Lp.LJ.ZW.Gj.dA.Qp.9l.6U.bT.XX.5A.Al.Ay.i7.Nl.b3.vw.rL.DE.G2.6M.QR.gx.sj.K6.pA.qY.qz.Ju.G1.kp.5p.fK.et");
}

#[test]
fn unbounded_hibe_auto_gen_test_113() {
   let k = 1;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "c0.TJ.Vm.Iw.i2.rK.qb.wy.By.yw.Hy.PF.rG.yZ.Cj.K1.gW.EV.9h.lk.oA.r0.aq.1j.CS.aL.ND.Dz.Fv.dm.gR.Wi.gh.IV.2A.wa.wS", "c0.TJ.Vm.Iw.i2.rK.qb.wy.By.yw.Hy.PF.rG.yZ.Cj.K1.gW.EV.9h.lk.oA.r0.aq.1j.CS.aL.ND.Dz.Fv.dm.gR.Wi.gh.IV.2A.wa.wS.t8.WV.h0.ru.ny.Pq.E5.Ha.5r.XH.aP.sM.OY");
}

#[test]
fn unbounded_hibe_auto_gen_test_114() {
   let k = 1;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "qq.WY.sG.27.Hc.BD.yW.07.B1.Qb.Vy.XP.ED.E5.fI.mU.se.eQ.7v.2w.mZ.Ca.rT.dP.EH.ne.Ay.V9.bq.ql.FZ.GT.r9.bx.x3.Z6.WU.kf.em.mn.UI.dy.TI.m1.7E.lj.iD.Nn", "qq.WY.sG.27.Hc.BD.yW.07.B1.Qb.Vy.XP.ED.E5.fI.mU.se.eQ.7v.2w.mZ.Ca.rT.dP.EH.ne.Ay.V9.bq.ql.FZ.GT.r9.bx.x3.Z6.WU.kf.em.mn.UI.dy.TI.m1.7E.lj.iD.Nn.Jc.Dh");
}

#[test]
fn unbounded_hibe_auto_gen_test_115() {
   let k = 1;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "WZ.Bs.T1.GY.ly.Lw.5Y.wT.YW.gi.J2.fk.g7.Cx.2U.x3.QX.0j.mQ.uO.Z5.v5.0n.Nj.O8.8r.wC.ec.ga.U0.IH.f9.b5.MB.Z9.cZ.cx.Ih.qu.2I.kt.r0.tb.Ir.9N.5c.mT.iJ.gP", "WZ.Bs.T1.GY.ly.Lw.5Y.wT.YW.gi.J2.fk.g7.Cx.2U.x3.QX.0j.mQ.uO.Z5.v5.0n.Nj.O8.8r.wC.ec.ga.U0.IH.f9.b5.MB.Z9.cZ.cx.Ih.qu.2I.kt.r0.tb.Ir.9N.5c.mT.iJ.gP.Rp");
}

#[test]
fn unbounded_hibe_auto_gen_test_116() {
   let k = 1;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "mZ.F5.hQ.j7.Ae.zg.97.bU.4m.fM.Di.wG.Hp.ZB.NE.Ku.jr.z5.ED.67.eU.56.VN.5b.Ln.CI.AT.qO.L8.uO.Lq.mK.LZ.lO.lw.Om.UQ.e6.16.5i.pa.KG.Ku.pl.a7.nm.6I.hN.ce.l9", "mZ.F5.hQ.j7.Ae.zg.97.bU.4m.fM.Di.wG.Hp.ZB.NE.Ku.jr.z5.ED.67.eU.56.VN.5b.Ln.CI.AT.qO.L8.uO.Lq.mK.LZ.lO.lw.Om.UQ.e6.16.5i.pa.KG.Ku.pl.a7.nm.6I.hN.ce.l9");
}

#[test]
fn unbounded_hibe_auto_gen_test_117() {
   let k = 1;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "sv", "sv.gl.Q4.Pt.Dq.mJ.Dm.Dw.RP.qw.NG.Cx.as.W2.Qe.Sg.Qm.Kf.0r.nY.cJ.By.Gh.fN.91.xA.jG.Ul.fj.mV.li.HU.kg.EE.xC.TR.Zt.2R.7d.2n.91.hF.EX.3r.nM.Yl.CP.og.mv.T5.Qc.x5.Bv.uC.z7.ZH.Rn.2d.yO.c3.A4.Vc.pp.AQ.WP.Cr.Uz.24.bo.wF.GZ.bk.d8.Bz.Ok.Ag.6y.T0.0g.09.70.5O.DJ.Kc.RB.sX.q7.lm.K6.tv.8q.jI.5u.jM.5W.Rf.11.ur.gP.fU");
}

#[test]
fn unbounded_hibe_auto_gen_test_118() {
   let k = 1;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "QV.82", "QV.82.Or.WW.TT.cq.Gy.2V.Xt.6p.js.uK.uy.oX.ML.R5.vc.oh.FH.lJ.hf.xS.NK.uB.1b.RI.ph.mz.WU.DM.He.IB.J7.sf.eF.MW.nE.sY.T1.ee.25.lY.Yv.fN.r7.h2.Bt.gQ.nq.7j.XM.ro.iv.0R.Us.i1.d7.TV.mO.cx.WU.4F.qc.eU.Oj.fM.9G.wv.Kf.bu.xR.SY.D7.U9.7S.Gh.aD.IE.kW.3D.Vt.ap.C1.SX.yS.jm.Ln.TR.ej.Yx.wB.78.9L.B0.Gq.Gr.Pw.X9.Zj.bH");
}

#[test]
fn unbounded_hibe_auto_gen_test_119() {
   let k = 1;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "cs.da.3v.1Y.5M.Jb.zM.8b.kE.sR.He.BS.HY.u0.qa.jz.Ju.tM.1V.MC.z5.Sf.5L.GL.hM", "cs.da.3v.1Y.5M.Jb.zM.8b.kE.sR.He.BS.HY.u0.qa.jz.Ju.tM.1V.MC.z5.Sf.5L.GL.hM.Hy.qD.SY.mq.YB.83.Bt.RH.4m.0L.lA.fd.7r.7V.wO.Gj.rO.eZ.rk.Am.zI.EL.AO.ec.nR.qa.JT.yx.Jc.68.Iw.mn.vR.NS.S3.8i.Ef.y8.4o.2R.rk.8W.tt.Cg.A6.I4.VS.t8.FF.Uk.ej.JQ.77.2s.Ya.Mb.Tr.ni.Hh.FR.HZ.GN.3m.PJ.qL.QF.mA.cb.qT.9M.H1.vL.l7.x1.lm");
}

#[test]
fn unbounded_hibe_auto_gen_test_120() {
   let k = 1;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "uO.w1.Hm.iF.CA.LX.wH.mM.pe.BV.rF.pU.GY.TS.Uz.Dz.NA.2S.OQ.8M.jA.yL.B9.oG.HH.9W.Qc.jD.9c.Lw.mv.0y.Gr.Ds.sf.5o.3H.L3.8w.BT.M9.90.rl.uf.dt.IN.u9.fP.75.9X", "uO.w1.Hm.iF.CA.LX.wH.mM.pe.BV.rF.pU.GY.TS.Uz.Dz.NA.2S.OQ.8M.jA.yL.B9.oG.HH.9W.Qc.jD.9c.Lw.mv.0y.Gr.Ds.sf.5o.3H.L3.8w.BT.M9.90.rl.uf.dt.IN.u9.fP.75.9X.iG.uY.BI.mi.65.Oc.Hb.v3.9A.VQ.2q.rs.j1.vG.eH.Me.sP.pk.q7.ft.hb.l5.nV.8J.Jh.HD.RG.qE.AD.V0.q3.Pn.yu.1p.4z.ka.Iy.86.6X.lr.yP.4I.47.X7.Ar.7I.6B.J4.JJ.sF");
}

#[test]
fn unbounded_hibe_auto_gen_test_121() {
   let k = 1;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Qv.z5.Be.BD.8G.BH.fd.Eg.3p.tq.WV.Ep.35.RJ.Rt.Tr.zm.BB.04.Mf.z8.OG.eB.6Y.R0.Kb.fM.0n.G7.qU.G7.LU.HW.yD.rL.87.4n.Yj.LH.ci.DE.wX.Za.Um.ZZ.kq.6a.a7.X9.9U.TV.AY.NV.oc.7d.YE.iJ.Br.z4.iK.FE.nx.oy.Wp.xQ.68.Ja.ws.cy.Gv.jm.aJ.Xw.Wq.xl", "Qv.z5.Be.BD.8G.BH.fd.Eg.3p.tq.WV.Ep.35.RJ.Rt.Tr.zm.BB.04.Mf.z8.OG.eB.6Y.R0.Kb.fM.0n.G7.qU.G7.LU.HW.yD.rL.87.4n.Yj.LH.ci.DE.wX.Za.Um.ZZ.kq.6a.a7.X9.9U.TV.AY.NV.oc.7d.YE.iJ.Br.z4.iK.FE.nx.oy.Wp.xQ.68.Ja.ws.cy.Gv.jm.aJ.Xw.Wq.xl.73.Ds.YY.e5.4K.GU.Rz.13.Wx.sB.s0.R1.pq.HG.qp.3d.Qr.Y8.LX.c4.p5.mG.RW.Xa.9V");
}

#[test]
fn unbounded_hibe_auto_gen_test_122() {
   let k = 1;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "GB.hn.Wm.bt.6U.JX.fl.CU.qS.al.V7.H7.qL.ot.n4.L6.se.qx.gS.N0.Is.n6.1X.kV.N0.E6.cr.W0.0O.ot.OH.HE.XN.44.tA.Xe.NB.w4.di.8W.o0.wo.uL.Y3.Ng.eF.da.mS.Xz.gy.xs.PS.2r.Tc.1B.Lc.Zw.ZM.26.0M.FG.DE.hY.Ak.MW.Cb.i7.8s.Zj.jG.Bp.HC.me.cI.lc.6J.hM.3u.yI.Lq.3p.9X.DL.Xg.ow.hM.TX.7s.0K.KG.56.43.fT.Cp.qZ.y3.Sz.CO", "GB.hn.Wm.bt.6U.JX.fl.CU.qS.al.V7.H7.qL.ot.n4.L6.se.qx.gS.N0.Is.n6.1X.kV.N0.E6.cr.W0.0O.ot.OH.HE.XN.44.tA.Xe.NB.w4.di.8W.o0.wo.uL.Y3.Ng.eF.da.mS.Xz.gy.xs.PS.2r.Tc.1B.Lc.Zw.ZM.26.0M.FG.DE.hY.Ak.MW.Cb.i7.8s.Zj.jG.Bp.HC.me.cI.lc.6J.hM.3u.yI.Lq.3p.9X.DL.Xg.ow.hM.TX.7s.0K.KG.56.43.fT.Cp.qZ.y3.Sz.CO.Rf.WP");
}

#[test]
fn unbounded_hibe_auto_gen_test_123() {
   let k = 1;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Jq.7h.1b.rD.O3.6G.OZ.IE.Yq.pT.Ix.DI.Kl.WV.d5.FL.lZ.dm.Gt.CT.0G.2u.PC.g7.w0.mb.0b.HF.mv.nl.FV.19.zZ.WT.5t.D7.rQ.Ww.dk.nv.P6.ca.nh.Ts.O1.c2.ER.WB.Kl.cS.Vn.gs.BW.6Y.tO.iQ.Cj.yx.OB.Z5.tj.Q8.zH.4v.hb.8E.iX.Qc.4O.u0.sx.Z4.Zi.xh.9W.15.qa.VO.FQ.AG.RP.fj.Sk.k5.lm.Jo.n2.EC.wu.lx.Um.XY.67.uX.GA.54.fO.BG.QW", "Jq.7h.1b.rD.O3.6G.OZ.IE.Yq.pT.Ix.DI.Kl.WV.d5.FL.lZ.dm.Gt.CT.0G.2u.PC.g7.w0.mb.0b.HF.mv.nl.FV.19.zZ.WT.5t.D7.rQ.Ww.dk.nv.P6.ca.nh.Ts.O1.c2.ER.WB.Kl.cS.Vn.gs.BW.6Y.tO.iQ.Cj.yx.OB.Z5.tj.Q8.zH.4v.hb.8E.iX.Qc.4O.u0.sx.Z4.Zi.xh.9W.15.qa.VO.FQ.AG.RP.fj.Sk.k5.lm.Jo.n2.EC.wu.lx.Um.XY.67.uX.GA.54.fO.BG.QW.mD");
}

#[test]
fn unbounded_hibe_auto_gen_test_124() {
   let k = 1;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "93.5k.Ju.Gj.TZ.WO.NY.uM.XU.O4.Yn.kw.QG.Ma.Wl.k0.17.Ss.pg.9L.7j.Rn.0e.gd.9q.6Y.JC.H1.uP.dn.bq.76.M8.pW.RD.2w.QG.In.3g.ki.MT.KJ.91.5u.PD.x5.LL.qc.IG.OE.lx.F5.KU.fT.55.nD.i3.g9.vg.oH.ZH.ga.b3.pI.mr.df.aj.Y5.mo.qW.rO.TO.Eb.DL.us.cK.KL.UK.o5.76.CK.zB.sP.x2.P6.UT.Nr.rG.4j.F6.yp.Jj.sy.RE.UE.GD.ez.9E.rD.ly", "93.5k.Ju.Gj.TZ.WO.NY.uM.XU.O4.Yn.kw.QG.Ma.Wl.k0.17.Ss.pg.9L.7j.Rn.0e.gd.9q.6Y.JC.H1.uP.dn.bq.76.M8.pW.RD.2w.QG.In.3g.ki.MT.KJ.91.5u.PD.x5.LL.qc.IG.OE.lx.F5.KU.fT.55.nD.i3.g9.vg.oH.ZH.ga.b3.pI.mr.df.aj.Y5.mo.qW.rO.TO.Eb.DL.us.cK.KL.UK.o5.76.CK.zB.sP.x2.P6.UT.Nr.rG.4j.F6.yp.Jj.sy.RE.UE.GD.ez.9E.rD.ly");
}

#[test]
fn unbounded_hibe_auto_gen_test_125() {
   let k = 2;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "fn", "fn");
}

#[test]
fn unbounded_hibe_auto_gen_test_126() {
   let k = 2;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "nL", "nL.bj");
}

#[test]
fn unbounded_hibe_auto_gen_test_127() {
   let k = 2;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "nF.Ad", "nF.Ad");
}

#[test]
fn unbounded_hibe_auto_gen_test_128() {
   let k = 2;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "8z", "8z.0I.aF.Y8.Qt");
}

#[test]
fn unbounded_hibe_auto_gen_test_129() {
   let k = 2;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "wl.xy", "wl.xy.dG.tu.ho");
}

#[test]
fn unbounded_hibe_auto_gen_test_130() {
   let k = 2;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "RG.wQ.yi", "RG.wQ.yi.Su.sw");
}

#[test]
fn unbounded_hibe_auto_gen_test_131() {
   let k = 2;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "5I.cr.kH.jK", "5I.cr.kH.jK.ut");
}

#[test]
fn unbounded_hibe_auto_gen_test_132() {
   let k = 2;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "6a.xH.eP.J3.PZ", "6a.xH.eP.J3.PZ");
}

#[test]
fn unbounded_hibe_auto_gen_test_133() {
   let k = 2;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "0K", "0K.Uf.DY.a6.eI.Xq.sY.jz.mU.jV");
}

#[test]
fn unbounded_hibe_auto_gen_test_134() {
   let k = 2;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "h0.eI", "h0.eI.pT.GK.1W.zc.Rw.zN.g3.RA");
}

#[test]
fn unbounded_hibe_auto_gen_test_135() {
   let k = 2;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "q7.jw.Dy.21.zx", "q7.jw.Dy.21.zx.Ny.53.jE.jW.ut");
}

#[test]
fn unbounded_hibe_auto_gen_test_136() {
   let k = 2;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "8p.hm.Zu.HU.bv.W7.5Z", "8p.hm.Zu.HU.bv.W7.5Z.Pa.KB.vc");
}

#[test]
fn unbounded_hibe_auto_gen_test_137() {
   let k = 2;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "DK.m1.0j.ai.eE.tg.JD.fE", "DK.m1.0j.ai.eE.tg.JD.fE.pp.72");
}

#[test]
fn unbounded_hibe_auto_gen_test_138() {
   let k = 2;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "o7.aZ.rR.pj.bO.mZ.Y9.LW.K7", "o7.aZ.rR.pj.bO.mZ.Y9.LW.K7.Es");
}

#[test]
fn unbounded_hibe_auto_gen_test_139() {
   let k = 2;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "X9.Ng.wo.FS.H6.Lw.2B.ud.Ub.Ks", "X9.Ng.wo.FS.H6.Lw.2B.ud.Ub.Ks");
}

#[test]
fn unbounded_hibe_auto_gen_test_140() {
   let k = 2;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "kT", "kT.f7.oU.ew.8n.cT.4a.kX.jj.Vp.h9.FU.V7.rN.Bq.fA.JU.s1.YA.eT.o2.7S.Is.Xr.Wi.FF.2o.2a.XA.Y9.yT.sD.Lm.6l.MQ.yh.4w.i5.ma.jI.7F.dN.TY.lr.lW.kC.HT.Yl.vS.W7");
}

#[test]
fn unbounded_hibe_auto_gen_test_141() {
   let k = 2;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "kY.4K", "kY.4K.7I.ZP.HY.gK.I2.ip.mp.L5.bp.jz.W5.DU.sV.S0.9a.US.x1.xX.b3.Pa.6N.5P.MY.nv.p2.MU.x1.Ve.fI.Hh.8o.CS.1v.0M.Hn.cf.d8.Pc.qw.DV.0Z.aR.Oq.x1.Qi.kP.yV.3e");
}

#[test]
fn unbounded_hibe_auto_gen_test_142() {
   let k = 2;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "MA.AZ.Qz.Gl.Z8.9z.Lg.8X.0Q.eV.28.qz", "MA.AZ.Qz.Gl.Z8.9z.Lg.8X.0Q.eV.28.qz.2l.jg.Pa.V0.N3.x6.0t.e7.Ov.QI.fh.Di.eN.XP.QV.ov.w8.KO.GC.zQ.Tu.US.Ah.SO.Ju.N3.iG.Ae.zN.uq.vZ.kh.Ry.Bg.un.4n.uO.wW");
}

#[test]
fn unbounded_hibe_auto_gen_test_143() {
   let k = 2;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "hh.5h.kB.eK.OA.lD.VG.Fp.X6.8B.sV.BL.Qw.v1.Wp.aW.QB.jv.sE.E8.yH.gE.EQ.ZE.K4", "hh.5h.kB.eK.OA.lD.VG.Fp.X6.8B.sV.BL.Qw.v1.Wp.aW.QB.jv.sE.E8.yH.gE.EQ.ZE.K4.PU.Kb.gZ.Xt.1z.CG.Lp.BN.hZ.RJ.oM.l2.At.UV.xs.gx.3S.EY.rT.7R.qd.r3.Sa.mt.fK");
}

#[test]
fn unbounded_hibe_auto_gen_test_144() {
   let k = 2;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "7j.0E.Dr.cc.7p.NR.Zf.gZ.B2.4F.2l.W5.DZ.3p.Lr.Bi.kI.Vl.lm.Mm.40.W8.iO.DN.bx.Lq.Tk.7X.rg.ch.nU.yc.O6.kP.TE.tg.KP", "7j.0E.Dr.cc.7p.NR.Zf.gZ.B2.4F.2l.W5.DZ.3p.Lr.Bi.kI.Vl.lm.Mm.40.W8.iO.DN.bx.Lq.Tk.7X.rg.ch.nU.yc.O6.kP.TE.tg.KP.4K.RE.i2.4q.1F.wj.Pe.XH.Jr.BA.2h.jr.rV");
}

#[test]
fn unbounded_hibe_auto_gen_test_145() {
   let k = 2;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "ku.ZL.Lh.Uo.HE.Qq.xB.nt.2m.o8.Hr.W9.oX.xS.wF.9k.dw.fM.Ly.LP.Xf.vX.WW.Gh.qe.pL.8h.ml.pd.Di.Az.HN.U8.iz.OV.m7.59.FO.dt.Oy.oI.K3.ET.ih.I2.Sm.q5.aU", "ku.ZL.Lh.Uo.HE.Qq.xB.nt.2m.o8.Hr.W9.oX.xS.wF.9k.dw.fM.Ly.LP.Xf.vX.WW.Gh.qe.pL.8h.ml.pd.Di.Az.HN.U8.iz.OV.m7.59.FO.dt.Oy.oI.K3.ET.ih.I2.Sm.q5.aU.rJ.aL");
}

#[test]
fn unbounded_hibe_auto_gen_test_146() {
   let k = 2;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Bm.L3.lv.84.nd.G3.5L.2N.AF.93.uw.KY.vx.cD.k9.62.Ol.ii.OS.Gn.ne.b5.hO.RS.j5.Bs.Co.Wj.IH.7w.sj.0h.r7.zR.S0.ox.1w.q8.x9.JD.we.Vd.uZ.es.1o.Ik.yI.xe.nK", "Bm.L3.lv.84.nd.G3.5L.2N.AF.93.uw.KY.vx.cD.k9.62.Ol.ii.OS.Gn.ne.b5.hO.RS.j5.Bs.Co.Wj.IH.7w.sj.0h.r7.zR.S0.ox.1w.q8.x9.JD.we.Vd.uZ.es.1o.Ik.yI.xe.nK.Bh");
}

#[test]
fn unbounded_hibe_auto_gen_test_147() {
   let k = 2;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "m3.UI.cJ.1L.cS.0V.VC.NA.jz.Xa.Xe.ob.tB.aa.cl.Z3.Km.9s.EV.FV.d2.Kf.TI.KQ.cL.Jm.nX.M5.71.Wd.hH.P7.Sn.uH.p2.s3.T2.ML.VM.UN.kg.Oo.Mc.0N.5D.eL.82.0B.Jw.l5", "m3.UI.cJ.1L.cS.0V.VC.NA.jz.Xa.Xe.ob.tB.aa.cl.Z3.Km.9s.EV.FV.d2.Kf.TI.KQ.cL.Jm.nX.M5.71.Wd.hH.P7.Sn.uH.p2.s3.T2.ML.VM.UN.kg.Oo.Mc.0N.5D.eL.82.0B.Jw.l5");
}

#[test]
fn unbounded_hibe_auto_gen_test_148() {
   let k = 2;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Mn", "Mn.37.IB.P5.Ij.z7.RG.uk.mg.pi.uJ.nC.Ev.SF.6Z.16.9L.Qa.zi.3P.Oc.AL.WD.Db.bc.vG.TI.pv.wP.zq.dm.Wt.5P.zY.Do.fy.eo.3N.Vt.HQ.q2.zc.OX.Yd.AK.Ps.uC.Cz.BL.f7.W2.lL.QQ.5A.O5.zL.OA.9N.fo.5D.u2.o2.lf.4L.Ps.nm.ck.CN.8y.FF.bu.uz.6l.21.nU.bA.85.U9.Qr.xq.Fs.yc.BO.sc.f3.uG.V0.g3.mf.VF.7p.vB.QF.vH.3t.Wh.Qd.tW.Op.et");
}

#[test]
fn unbounded_hibe_auto_gen_test_149() {
   let k = 2;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "LM.ys", "LM.ys.yw.sc.ON.Kq.pb.6c.Og.TW.Ut.Xj.3s.wa.Uf.bW.QC.ZQ.UA.xB.DI.ej.rf.6g.AR.I5.sD.WF.Gp.9O.aS.He.9l.VA.SY.tR.XX.e7.Hx.gq.Xy.TI.qe.VE.Il.32.1z.Oo.Vp.pB.Fn.rY.yu.GQ.zd.by.Me.rn.FP.ni.SX.Oj.By.Dl.6m.Tv.3H.Jf.R0.JZ.Uh.9E.kx.5q.5C.Os.9i.xG.YR.zX.V2.iM.cS.lR.tY.X0.y0.9Q.gE.Kl.Du.ZV.ya.kE.dg.j9.at.9Z.HQ.xa");
}

#[test]
fn unbounded_hibe_auto_gen_test_150() {
   let k = 2;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "fe.BR.yY.rT.NJ.sh.bm.Af.tJ.cX.4b.I5.3E.oO.zg.J6.nx.Ee.wd.zx.eH.tr.rQ.xd.7e", "fe.BR.yY.rT.NJ.sh.bm.Af.tJ.cX.4b.I5.3E.oO.zg.J6.nx.Ee.wd.zx.eH.tr.rQ.xd.7e.jJ.ph.sL.wR.cG.nX.Tc.d4.U4.kp.FT.Tb.36.nN.38.0k.6g.OE.fN.0v.nX.VP.hS.Fn.AZ.u6.QR.OY.4A.Dg.6i.jc.5A.sY.eF.fL.YB.KP.iz.FR.Pu.eZ.ui.35.De.aP.1S.ey.JH.Yc.sK.9k.Ze.e4.7g.yZ.RY.nj.ti.dv.rs.FM.ZV.3i.wJ.cT.kY.pK.b1.1n.ay.gh.y0.rS.Ed");
}

#[test]
fn unbounded_hibe_auto_gen_test_151() {
   let k = 2;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "fc.Fo.P9.ps.dr.HE.QF.z6.cs.0z.DH.JZ.Az.oG.0C.If.S9.DK.nt.K8.tT.KG.38.Yi.Se.BS.GD.Lv.jt.8Z.x1.Wu.kS.FT.7n.F3.vV.Iv.jp.2a.OP.oE.Hj.O5.iV.Wt.Rs.VC.mR.8N", "fc.Fo.P9.ps.dr.HE.QF.z6.cs.0z.DH.JZ.Az.oG.0C.If.S9.DK.nt.K8.tT.KG.38.Yi.Se.BS.GD.Lv.jt.8Z.x1.Wu.kS.FT.7n.F3.vV.Iv.jp.2a.OP.oE.Hj.O5.iV.Wt.Rs.VC.mR.8N.Ru.PV.yK.Zw.jW.7K.us.LK.Df.8k.9a.wX.V7.dg.Ko.3y.Tn.te.Jd.74.L0.pU.uX.Xx.o5.No.vU.pq.Ly.uY.RK.Oy.vF.rl.YX.gD.NY.iz.YX.Dc.2d.ib.5A.6V.lq.7q.nK.Wh.a8.5B");
}

#[test]
fn unbounded_hibe_auto_gen_test_152() {
   let k = 2;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "CV.bs.Kd.5u.bf.AU.Jh.H5.FP.rf.Vj.Pg.CY.uZ.iM.Az.zt.mU.hS.in.vS.vk.Em.qV.MS.Cw.wf.o2.cT.W3.3J.kc.Rl.Li.VS.kD.sy.hQ.Hg.BL.xP.mF.tx.b6.4k.Lq.P3.1f.Dl.1Y.a3.dA.Zd.zi.ca.6U.P4.XQ.05.Nz.JS.JW.uE.tL.5o.Hj.Wg.nm.3x.Up.QJ.r4.b4.0a.ob", "CV.bs.Kd.5u.bf.AU.Jh.H5.FP.rf.Vj.Pg.CY.uZ.iM.Az.zt.mU.hS.in.vS.vk.Em.qV.MS.Cw.wf.o2.cT.W3.3J.kc.Rl.Li.VS.kD.sy.hQ.Hg.BL.xP.mF.tx.b6.4k.Lq.P3.1f.Dl.1Y.a3.dA.Zd.zi.ca.6U.P4.XQ.05.Nz.JS.JW.uE.tL.5o.Hj.Wg.nm.3x.Up.QJ.r4.b4.0a.ob.oW.la.xc.Q1.49.V4.Qj.KM.K7.FM.KW.C2.Hm.8c.Nf.sx.Cu.Y5.qR.cR.Jt.Dv.vv.Ye.mj");
}

#[test]
fn unbounded_hibe_auto_gen_test_153() {
   let k = 2;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "zY.eU.my.Tx.PB.AS.DZ.6y.Bi.K7.7H.6I.Af.xP.Md.k5.uJ.pj.yV.3C.DG.15.0u.Te.aM.Tz.lF.cP.9A.hO.v8.HM.Xb.l7.DL.M9.tN.vY.Pf.8R.RA.8L.xo.Hi.PB.Ue.Cj.aY.Zs.Oi.OB.v4.gR.qU.uN.9z.SO.nH.Qo.8x.9N.LF.xj.5s.43.Zk.DF.VX.Fj.2x.rY.tE.J2.n8.Y9.ho.Pm.Rg.vY.aO.6g.Pw.ot.N8.1N.cb.ce.LV.t6.Ld.7J.wJ.l3.0b.Hl.jT.eU.4k", "zY.eU.my.Tx.PB.AS.DZ.6y.Bi.K7.7H.6I.Af.xP.Md.k5.uJ.pj.yV.3C.DG.15.0u.Te.aM.Tz.lF.cP.9A.hO.v8.HM.Xb.l7.DL.M9.tN.vY.Pf.8R.RA.8L.xo.Hi.PB.Ue.Cj.aY.Zs.Oi.OB.v4.gR.qU.uN.9z.SO.nH.Qo.8x.9N.LF.xj.5s.43.Zk.DF.VX.Fj.2x.rY.tE.J2.n8.Y9.ho.Pm.Rg.vY.aO.6g.Pw.ot.N8.1N.cb.ce.LV.t6.Ld.7J.wJ.l3.0b.Hl.jT.eU.4k.0H.8C");
}

#[test]
fn unbounded_hibe_auto_gen_test_154() {
   let k = 2;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Tp.gi.xl.a3.UE.m6.Tw.ga.i8.pj.aF.9t.Mk.ku.OC.fx.Ti.5k.Tm.MG.vr.jc.P6.pz.5w.MB.EY.zx.Ck.x3.Ny.6F.gz.d8.Uq.ST.jq.8t.pB.nZ.VC.yn.FH.DP.iw.va.uO.tx.ki.nS.eb.qe.Ku.fr.QZ.sF.Ys.8V.S7.W7.Q1.Qm.Ep.MX.Dd.oI.og.YF.5z.DT.Lb.cP.KW.zv.LJ.qG.lk.2U.yI.ye.WR.XF.hD.qF.Jw.oH.WU.qb.hI.WI.JS.6w.bR.h8.iD.yj.9B.bH.iq", "Tp.gi.xl.a3.UE.m6.Tw.ga.i8.pj.aF.9t.Mk.ku.OC.fx.Ti.5k.Tm.MG.vr.jc.P6.pz.5w.MB.EY.zx.Ck.x3.Ny.6F.gz.d8.Uq.ST.jq.8t.pB.nZ.VC.yn.FH.DP.iw.va.uO.tx.ki.nS.eb.qe.Ku.fr.QZ.sF.Ys.8V.S7.W7.Q1.Qm.Ep.MX.Dd.oI.og.YF.5z.DT.Lb.cP.KW.zv.LJ.qG.lk.2U.yI.ye.WR.XF.hD.qF.Jw.oH.WU.qb.hI.WI.JS.6w.bR.h8.iD.yj.9B.bH.iq.bJ");
}

#[test]
fn unbounded_hibe_auto_gen_test_155() {
   let k = 2;
   let gamma = 1;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "mw.m8.kJ.k5.2p.01.ab.Ck.8Y.RO.Og.CA.2L.3o.In.hb.iq.IK.8A.oe.eM.t6.Z0.VQ.3r.Hc.Wj.26.0i.4q.wU.u6.37.Sn.ev.5E.Pd.7y.CO.mn.og.NE.FC.Wp.Eg.Iq.8i.O3.M4.C3.7k.O0.Ki.6t.c9.7u.K4.hy.Ge.Oo.7N.r4.33.yi.gc.C7.dl.Yk.oV.uF.Ss.ka.5P.RK.cp.xi.JF.CC.JO.7T.y1.QO.Rl.AX.zq.t2.l7.Vk.zZ.rj.3F.w4.Pv.Ts.Rz.HA.QP.qP.Nd.ao", "mw.m8.kJ.k5.2p.01.ab.Ck.8Y.RO.Og.CA.2L.3o.In.hb.iq.IK.8A.oe.eM.t6.Z0.VQ.3r.Hc.Wj.26.0i.4q.wU.u6.37.Sn.ev.5E.Pd.7y.CO.mn.og.NE.FC.Wp.Eg.Iq.8i.O3.M4.C3.7k.O0.Ki.6t.c9.7u.K4.hy.Ge.Oo.7N.r4.33.yi.gc.C7.dl.Yk.oV.uF.Ss.ka.5P.RK.cp.xi.JF.CC.JO.7T.y1.QO.Rl.AX.zq.t2.l7.Vk.zZ.rj.3F.w4.Pv.Ts.Rz.HA.QP.qP.Nd.ao");
}

#[test]
fn unbounded_hibe_auto_gen_test_156() {
   let k = 2;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "HC", "HC");
}

#[test]
fn unbounded_hibe_auto_gen_test_157() {
   let k = 2;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "XG", "XG.UK");
}

#[test]
fn unbounded_hibe_auto_gen_test_158() {
   let k = 2;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "K2.ei", "K2.ei");
}

#[test]
fn unbounded_hibe_auto_gen_test_159() {
   let k = 2;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "p9", "p9.VN.zp.Bu.nW");
}

#[test]
fn unbounded_hibe_auto_gen_test_160() {
   let k = 2;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "9n.ZQ", "9n.ZQ.av.vR.zl");
}

#[test]
fn unbounded_hibe_auto_gen_test_161() {
   let k = 2;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "vs.E9.my", "vs.E9.my.aS.0B");
}

#[test]
fn unbounded_hibe_auto_gen_test_162() {
   let k = 2;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "iP.rG.k2.JH", "iP.rG.k2.JH.ye");
}

#[test]
fn unbounded_hibe_auto_gen_test_163() {
   let k = 2;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "re.em.Bp.vm.oP", "re.em.Bp.vm.oP");
}

#[test]
fn unbounded_hibe_auto_gen_test_164() {
   let k = 2;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Tj", "Tj.Vx.8A.X1.ZT.Cj.Qm.qJ.Ts.Qo");
}

#[test]
fn unbounded_hibe_auto_gen_test_165() {
   let k = 2;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "XY.kr", "XY.kr.LR.uK.op.N4.E4.8W.OC.ku");
}

#[test]
fn unbounded_hibe_auto_gen_test_166() {
   let k = 2;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Xd.aj.Zj.53.2X", "Xd.aj.Zj.53.2X.qa.DL.5l.QB.SF");
}

#[test]
fn unbounded_hibe_auto_gen_test_167() {
   let k = 2;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "O8.Uh.vq.TC.zj.v5.T9", "O8.Uh.vq.TC.zj.v5.T9.EV.sN.TZ");
}

#[test]
fn unbounded_hibe_auto_gen_test_168() {
   let k = 2;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "om.cA.EV.tY.hz.Jz.04.U1", "om.cA.EV.tY.hz.Jz.04.U1.29.zn");
}

#[test]
fn unbounded_hibe_auto_gen_test_169() {
   let k = 2;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "lf.0E.3Y.1v.rv.aD.hL.hd.gl", "lf.0E.3Y.1v.rv.aD.hL.hd.gl.wp");
}

#[test]
fn unbounded_hibe_auto_gen_test_170() {
   let k = 2;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "mi.oH.2G.lP.QH.ZA.54.QN.Zd.tq", "mi.oH.2G.lP.QH.ZA.54.QN.Zd.tq");
}

#[test]
fn unbounded_hibe_auto_gen_test_171() {
   let k = 2;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Ze", "Ze.Wn.71.Nt.Xf.Q4.4q.7w.TB.8Z.rq.bo.oQ.Q2.jA.H3.GL.pc.Hw.iI.2D.RS.9C.Vq.Fn.MD.qa.o7.Bq.CP.2A.LF.R1.k6.tZ.2g.mY.bW.O9.B7.uF.0K.n5.Xz.PE.va.AO.91.Hp.wR");
}

#[test]
fn unbounded_hibe_auto_gen_test_172() {
   let k = 2;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "H0.Gu", "H0.Gu.bT.MB.yt.iG.gR.1V.m0.4G.kv.HT.sq.fC.5W.42.LY.xg.iq.wC.Sf.G0.66.Pg.rN.fC.wu.9I.vJ.mq.VP.Ol.9i.dM.zV.Ai.PW.Yw.D8.89.62.6A.hM.RX.qq.M2.cj.R4.YD.Bf");
}

#[test]
fn unbounded_hibe_auto_gen_test_173() {
   let k = 2;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "tc.qm.y9.fb.ue.1b.z6.EU.zj.FJ.77.Ps", "tc.qm.y9.fb.ue.1b.z6.EU.zj.FJ.77.Ps.VR.9b.iy.AP.VO.dk.VI.PE.3W.LA.km.PI.T5.Ns.Bo.UT.2L.Hn.L1.cn.IH.9c.J2.ZK.qk.Vg.VB.1Y.jz.EF.QP.hd.0O.Ns.I2.Jg.Sa.xH");
}

#[test]
fn unbounded_hibe_auto_gen_test_174() {
   let k = 2;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "oe.K9.7h.ul.S8.pB.9X.A0.H3.y7.An.5P.qC.0i.71.So.rB.nE.sw.YH.Rh.an.Aq.X9.Gi", "oe.K9.7h.ul.S8.pB.9X.A0.H3.y7.An.5P.qC.0i.71.So.rB.nE.sw.YH.Rh.an.Aq.X9.Gi.Ph.yU.CZ.zc.os.eO.C2.OM.XF.BD.eY.qx.dm.kS.Sl.WD.f6.zo.13.zO.nl.Ve.z3.io.fs");
}

#[test]
fn unbounded_hibe_auto_gen_test_175() {
   let k = 2;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Wm.WF.82.Sv.iI.vC.UU.KB.CQ.wb.Lw.GG.cE.6M.ZN.pn.WV.bX.b1.UM.os.iw.8Z.dF.US.Dz.jA.CR.Vm.iO.DI.Jc.bj.RW.R6.HD.hL", "Wm.WF.82.Sv.iI.vC.UU.KB.CQ.wb.Lw.GG.cE.6M.ZN.pn.WV.bX.b1.UM.os.iw.8Z.dF.US.Dz.jA.CR.Vm.iO.DI.Jc.bj.RW.R6.HD.hL.41.an.Qs.0f.kb.oK.F6.l7.XN.j1.bT.IC.qY");
}

#[test]
fn unbounded_hibe_auto_gen_test_176() {
   let k = 2;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Lz.ay.Qu.av.vA.lt.nw.qn.Zi.4a.lA.VM.6N.CG.Ua.wd.YX.5K.LE.f8.j7.gR.FX.Q3.FR.3f.8s.1H.jD.JL.zm.Uc.pT.EU.Be.cO.bt.YT.av.vC.7d.qI.bt.CE.gI.yq.JE.zu", "Lz.ay.Qu.av.vA.lt.nw.qn.Zi.4a.lA.VM.6N.CG.Ua.wd.YX.5K.LE.f8.j7.gR.FX.Q3.FR.3f.8s.1H.jD.JL.zm.Uc.pT.EU.Be.cO.bt.YT.av.vC.7d.qI.bt.CE.gI.yq.JE.zu.x2.RE");
}

#[test]
fn unbounded_hibe_auto_gen_test_177() {
   let k = 2;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "AO.je.Z6.HW.FU.B4.wf.6A.hg.79.HD.mX.Ga.HZ.D2.l2.EQ.cf.TT.mn.7G.pD.QD.3g.5n.kv.Ik.q7.ii.Vv.UR.k7.sV.Cq.Sx.Fi.O0.Nm.tO.YH.v3.k8.76.ac.1o.2P.9n.NZ.RA", "AO.je.Z6.HW.FU.B4.wf.6A.hg.79.HD.mX.Ga.HZ.D2.l2.EQ.cf.TT.mn.7G.pD.QD.3g.5n.kv.Ik.q7.ii.Vv.UR.k7.sV.Cq.Sx.Fi.O0.Nm.tO.YH.v3.k8.76.ac.1o.2P.9n.NZ.RA.pH");
}

#[test]
fn unbounded_hibe_auto_gen_test_178() {
   let k = 2;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "uF.VC.c1.9O.kW.oM.r4.Kj.WO.K8.7j.Rb.Eu.qM.ka.3d.yd.DD.ph.4J.X2.jp.vK.Vm.Q5.Wj.1d.uy.Pp.dX.ET.j3.MY.V0.ld.sK.64.BD.Ca.U5.Tn.nh.SQ.oy.DN.r6.cw.re.dM.Eo", "uF.VC.c1.9O.kW.oM.r4.Kj.WO.K8.7j.Rb.Eu.qM.ka.3d.yd.DD.ph.4J.X2.jp.vK.Vm.Q5.Wj.1d.uy.Pp.dX.ET.j3.MY.V0.ld.sK.64.BD.Ca.U5.Tn.nh.SQ.oy.DN.r6.cw.re.dM.Eo");
}

#[test]
fn unbounded_hibe_auto_gen_test_179() {
   let k = 2;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "tF", "tF.eo.PK.uM.F9.o9.6n.fO.WI.9m.Tn.fu.C7.87.Xd.3h.UV.Du.kT.2v.gG.BZ.WD.a7.ei.QZ.ND.HY.Ya.jO.p9.TM.VE.YT.eb.ES.CC.nN.YM.iy.lE.qb.9j.0H.k8.W6.AY.hJ.r6.Qo.Gi.Fe.Ea.eJ.I7.Bc.c6.09.Wb.LK.im.X4.cX.u7.Dx.oZ.xj.G5.TT.ir.Pp.Uo.bm.02.n4.fL.GX.P4.NO.ub.XQ.lz.pE.3b.UM.zP.U2.Vs.pX.ly.X3.ik.Sl.Xr.OK.Ho.ys.L7.VE.Wv");
}

#[test]
fn unbounded_hibe_auto_gen_test_180() {
   let k = 2;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "WV.cl", "WV.cl.WL.fm.br.lp.gm.8O.Jq.k5.F2.Hl.zi.qo.BE.3w.F7.Rr.6L.T7.eF.qw.yr.tm.MK.2B.W6.6K.b2.Gi.eg.pu.po.Q1.bX.7U.mU.WL.Wr.w8.RS.sk.0K.pn.I8.nb.Wj.UP.vA.F6.hE.RB.uD.0f.Jq.bE.m1.f6.NV.S6.AG.Lr.lA.Og.4Z.9W.Ly.zM.qV.h5.Lj.UE.Ey.5V.rZ.eR.7x.Kj.it.Ne.cg.ko.Rk.HR.Th.1y.1U.NJ.9Y.Wd.6U.Bj.yz.tb.CU.Lz.Eh.NL.OR.m2");
}

#[test]
fn unbounded_hibe_auto_gen_test_181() {
   let k = 2;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "bg.OW.ii.IY.d8.Ka.NZ.yX.mM.bj.JM.Wp.8A.j8.E2.o0.xD.gO.Ak.Kd.Q7.f0.Rd.LS.XH", "bg.OW.ii.IY.d8.Ka.NZ.yX.mM.bj.JM.Wp.8A.j8.E2.o0.xD.gO.Ak.Kd.Q7.f0.Rd.LS.XH.Wc.tP.Wk.nw.Yy.Co.4G.hm.2M.0S.gV.VP.PK.Dv.Nw.AC.TS.2v.XX.3I.Xe.vO.d9.ZG.hz.FL.pU.kn.O3.gE.Ap.Az.pk.P4.Lz.jT.cf.2I.wj.Nr.77.Jf.vD.vy.5P.GN.VI.we.HJ.nl.av.GX.5z.sh.f3.Lk.h8.lx.kd.nG.c4.qy.Gi.hQ.gp.VS.9B.yk.z3.IW.a4.vH.cy.62.Z1");
}

#[test]
fn unbounded_hibe_auto_gen_test_182() {
   let k = 2;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "B3.Me.sC.ZC.XX.X3.en.vO.w3.2v.YC.Sm.LV.P9.aS.kX.Aw.zB.fZ.Jr.M1.Di.6N.Gm.LW.2d.y4.Uv.ic.XR.8b.Qq.lf.0W.Gf.KK.an.uW.oa.Di.M1.kS.Jz.aj.BQ.Wh.CN.TZ.cL.oB", "B3.Me.sC.ZC.XX.X3.en.vO.w3.2v.YC.Sm.LV.P9.aS.kX.Aw.zB.fZ.Jr.M1.Di.6N.Gm.LW.2d.y4.Uv.ic.XR.8b.Qq.lf.0W.Gf.KK.an.uW.oa.Di.M1.kS.Jz.aj.BQ.Wh.CN.TZ.cL.oB.WL.t2.I0.Xi.tj.Hj.8y.6f.IE.bE.uq.0F.3C.Dy.qG.ol.zq.A2.wb.JO.mL.Er.6z.yq.11.S1.Xp.s5.7Q.GK.fa.P7.bI.KX.55.7E.hk.ct.ro.07.z7.Hy.Bo.Y1.SR.8Q.yc.38.vg.H6");
}

#[test]
fn unbounded_hibe_auto_gen_test_183() {
   let k = 2;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "S1.z0.8F.fc.9N.Na.E8.Xf.cf.IU.nL.YT.n8.k3.Hb.Tu.Gp.ww.Cl.cR.H9.sL.CB.UD.ac.az.Ni.kk.OA.ht.c5.H5.9W.eR.EW.Hi.ZG.pu.LM.FD.9Q.dE.NQ.xV.wz.BU.Lf.cJ.DF.ls.l9.md.tD.2d.XZ.Ua.9U.jt.3d.Mh.3E.lM.50.Sz.MV.pn.EB.0a.KK.Kx.rX.OQ.4q.F7.HT", "S1.z0.8F.fc.9N.Na.E8.Xf.cf.IU.nL.YT.n8.k3.Hb.Tu.Gp.ww.Cl.cR.H9.sL.CB.UD.ac.az.Ni.kk.OA.ht.c5.H5.9W.eR.EW.Hi.ZG.pu.LM.FD.9Q.dE.NQ.xV.wz.BU.Lf.cJ.DF.ls.l9.md.tD.2d.XZ.Ua.9U.jt.3d.Mh.3E.lM.50.Sz.MV.pn.EB.0a.KK.Kx.rX.OQ.4q.F7.HT.Tx.qT.gm.TW.9B.St.E1.1R.Ll.g9.iZ.dI.s0.jU.W7.LV.V2.UG.wc.8n.bg.Cl.0K.CZ.Z5");
}

#[test]
fn unbounded_hibe_auto_gen_test_184() {
   let k = 2;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "EA.7n.09.ja.sZ.hD.aM.6E.Xh.Bk.th.rO.5Q.HY.in.NK.Yz.uM.1p.rK.uJ.DC.Ab.wM.g5.Ph.Ek.CC.p0.OS.OL.h3.Bz.De.uZ.fd.bz.7S.99.6Z.Qe.se.Ah.kz.nw.gv.1N.H4.tK.FZ.T6.GS.YK.KI.Mu.iP.U5.kQ.sj.g1.6p.Wi.O5.5C.uy.Rp.nF.aT.yj.SS.We.dK.Vt.pK.lc.u0.yu.3X.i4.fX.0e.BN.F3.TW.yL.9t.Qx.JF.4r.3N.vq.8n.57.jb.kp.oR.gj.g1", "EA.7n.09.ja.sZ.hD.aM.6E.Xh.Bk.th.rO.5Q.HY.in.NK.Yz.uM.1p.rK.uJ.DC.Ab.wM.g5.Ph.Ek.CC.p0.OS.OL.h3.Bz.De.uZ.fd.bz.7S.99.6Z.Qe.se.Ah.kz.nw.gv.1N.H4.tK.FZ.T6.GS.YK.KI.Mu.iP.U5.kQ.sj.g1.6p.Wi.O5.5C.uy.Rp.nF.aT.yj.SS.We.dK.Vt.pK.lc.u0.yu.3X.i4.fX.0e.BN.F3.TW.yL.9t.Qx.JF.4r.3N.vq.8n.57.jb.kp.oR.gj.g1.4l.08");
}

#[test]
fn unbounded_hibe_auto_gen_test_185() {
   let k = 2;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "PT.oo.51.2O.aj.4C.XW.84.WI.Mf.oI.TC.kg.pj.QM.JG.8q.zN.Xv.Gf.rn.U3.q9.Ch.Ss.yM.dA.oY.G7.TR.Rg.Yy.3B.OJ.2a.7p.iD.4d.OQ.NH.BS.VG.j5.8m.ik.Lt.9o.Uv.vB.RN.Ji.ED.6E.lw.3L.d0.Zj.8N.D4.DZ.Kj.r9.F6.qO.ap.Xa.Uo.M0.4x.1t.tx.oI.0U.Kz.Mw.qu.ny.9v.RS.ks.hr.yw.aR.L9.2h.WX.JX.nQ.Ny.iW.kH.sc.Zp.vc.Sc.BV.tt.4i.mp", "PT.oo.51.2O.aj.4C.XW.84.WI.Mf.oI.TC.kg.pj.QM.JG.8q.zN.Xv.Gf.rn.U3.q9.Ch.Ss.yM.dA.oY.G7.TR.Rg.Yy.3B.OJ.2a.7p.iD.4d.OQ.NH.BS.VG.j5.8m.ik.Lt.9o.Uv.vB.RN.Ji.ED.6E.lw.3L.d0.Zj.8N.D4.DZ.Kj.r9.F6.qO.ap.Xa.Uo.M0.4x.1t.tx.oI.0U.Kz.Mw.qu.ny.9v.RS.ks.hr.yw.aR.L9.2h.WX.JX.nQ.Ny.iW.kH.sc.Zp.vc.Sc.BV.tt.4i.mp.KM");
}

#[test]
fn unbounded_hibe_auto_gen_test_186() {
   let k = 2;
   let gamma = 4;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "JK.4X.gk.zK.rT.Tl.na.6L.zN.Og.B7.HH.kS.1j.7h.h4.G9.38.04.Nv.BC.4G.Wb.Mh.3x.zC.YX.4Q.A5.hw.mx.vp.XH.AP.UI.u9.cb.UT.AO.Vh.iN.9A.OW.Ga.Mu.fY.G1.1J.LH.lD.nO.7G.OI.Sg.Pf.1R.5h.sk.ib.zc.GG.Ia.wK.y4.K3.bL.13.3P.4F.XL.VD.dI.YH.CS.3q.I0.eX.f8.G9.Cy.Wx.Ht.f6.s5.g7.Wa.Vx.5n.Nr.q7.wz.LV.Rs.iq.Pa.K5.yI.zQ.PY.qX", "JK.4X.gk.zK.rT.Tl.na.6L.zN.Og.B7.HH.kS.1j.7h.h4.G9.38.04.Nv.BC.4G.Wb.Mh.3x.zC.YX.4Q.A5.hw.mx.vp.XH.AP.UI.u9.cb.UT.AO.Vh.iN.9A.OW.Ga.Mu.fY.G1.1J.LH.lD.nO.7G.OI.Sg.Pf.1R.5h.sk.ib.zc.GG.Ia.wK.y4.K3.bL.13.3P.4F.XL.VD.dI.YH.CS.3q.I0.eX.f8.G9.Cy.Wx.Ht.f6.s5.g7.Wa.Vx.5n.Nr.q7.wz.LV.Rs.iq.Pa.K5.yI.zQ.PY.qX");
}

#[test]
fn unbounded_hibe_auto_gen_test_187() {
   let k = 2;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "AR", "AR");
}

#[test]
fn unbounded_hibe_auto_gen_test_188() {
   let k = 2;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "1j", "1j.Du");
}

#[test]
fn unbounded_hibe_auto_gen_test_189() {
   let k = 2;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "nh.u5", "nh.u5");
}

#[test]
fn unbounded_hibe_auto_gen_test_190() {
   let k = 2;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "hS", "hS.0V.WF.cM.VC");
}

#[test]
fn unbounded_hibe_auto_gen_test_191() {
   let k = 2;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "CT.nH", "CT.nH.Vf.F3.Pf");
}

#[test]
fn unbounded_hibe_auto_gen_test_192() {
   let k = 2;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "bO.Sd.5U", "bO.Sd.5U.e7.If");
}

#[test]
fn unbounded_hibe_auto_gen_test_193() {
   let k = 2;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "s1.oK.hj.Cz", "s1.oK.hj.Cz.A7");
}

#[test]
fn unbounded_hibe_auto_gen_test_194() {
   let k = 2;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "fB.re.mD.fm.Rr", "fB.re.mD.fm.Rr");
}

#[test]
fn unbounded_hibe_auto_gen_test_195() {
   let k = 2;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "wO", "wO.HQ.8s.Zd.CK.mH.4k.GE.r9.TS");
}

#[test]
fn unbounded_hibe_auto_gen_test_196() {
   let k = 2;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "kO.0H", "kO.0H.7Z.e6.NF.cl.BQ.Gy.Ik.Cy");
}

#[test]
fn unbounded_hibe_auto_gen_test_197() {
   let k = 2;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "vn.oo.j8.Ld.mo", "vn.oo.j8.Ld.mo.p1.13.nQ.5Z.b3");
}

#[test]
fn unbounded_hibe_auto_gen_test_198() {
   let k = 2;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "tD.On.Rd.nh.t1.an.nD", "tD.On.Rd.nh.t1.an.nD.O7.1T.9c");
}

#[test]
fn unbounded_hibe_auto_gen_test_199() {
   let k = 2;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "54.0h.qA.bq.l4.Vm.mt.eI", "54.0h.qA.bq.l4.Vm.mt.eI.mB.8Z");
}

#[test]
fn unbounded_hibe_auto_gen_test_200() {
   let k = 2;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "J6.U9.52.jw.Nk.SU.AY.bg.FB", "J6.U9.52.jw.Nk.SU.AY.bg.FB.qr");
}

#[test]
fn unbounded_hibe_auto_gen_test_201() {
   let k = 2;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "sa.qM.RA.OI.Ll.fd.Mm.L8.qo.Zl", "sa.qM.RA.OI.Ll.fd.Mm.L8.qo.Zl");
}

#[test]
fn unbounded_hibe_auto_gen_test_202() {
   let k = 2;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "RH", "RH.Ce.y0.Pq.mB.4N.LP.82.sq.u8.N1.rV.KO.7K.Z2.e0.n0.d5.75.vd.3y.6Y.o8.qs.Bw.z9.ZR.nK.73.90.uM.Ak.Z7.Pm.ls.y4.5f.zn.N7.jy.12.03.SF.At.3h.Bz.iZ.nw.yP.dX");
}

#[test]
fn unbounded_hibe_auto_gen_test_203() {
   let k = 2;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "DT.SN", "DT.SN.eX.dd.R5.IY.ef.1t.sr.bw.a0.3Q.rt.Ea.Up.Zv.Cn.nz.hK.hN.bR.Mo.Fr.Df.Xv.pd.vv.81.0m.N7.cI.Py.yK.6Z.dY.Fj.BU.gD.gT.RX.4v.Ov.eH.An.VJ.6E.t0.V1.dr.mk");
}

#[test]
fn unbounded_hibe_auto_gen_test_204() {
   let k = 2;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "QM.Qb.X8.9o.8f.jV.ga.3r.Iu.CR.6z.C4", "QM.Qb.X8.9o.8f.jV.ga.3r.Iu.CR.6z.C4.7L.7Q.iL.V1.Nl.XA.Mj.eS.Pw.1h.i6.Wh.NJ.cE.j6.5D.oJ.nV.t2.xs.R6.2N.RS.nW.lG.kl.Uy.nw.SW.bh.YL.xB.9F.hU.qi.Q8.hD.D6");
}

#[test]
fn unbounded_hibe_auto_gen_test_205() {
   let k = 2;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "0V.rl.ku.6i.K3.og.9f.Ue.tz.lo.av.GU.FG.f3.IQ.Rf.xV.Px.2v.9F.Q7.QZ.ns.xI.KD", "0V.rl.ku.6i.K3.og.9f.Ue.tz.lo.av.GU.FG.f3.IQ.Rf.xV.Px.2v.9F.Q7.QZ.ns.xI.KD.y5.ry.xq.HJ.L6.NB.hC.hl.5M.kl.nI.EV.Us.8S.Mr.q2.7r.ir.Tu.1D.xm.LC.bV.i2.Sw");
}

#[test]
fn unbounded_hibe_auto_gen_test_206() {
   let k = 2;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Dr.8S.Ly.du.tC.Yl.Ar.40.6U.9H.70.NN.bN.kL.cs.ih.G8.N0.3H.a1.bl.Cu.g4.ez.Ra.Fs.Wx.bw.a6.2P.aN.Na.6o.ly.Hw.31.Vx", "Dr.8S.Ly.du.tC.Yl.Ar.40.6U.9H.70.NN.bN.kL.cs.ih.G8.N0.3H.a1.bl.Cu.g4.ez.Ra.Fs.Wx.bw.a6.2P.aN.Na.6o.ly.Hw.31.Vx.jk.HC.ze.RZ.Th.9e.fi.Zo.nO.kr.qt.uG.DX");
}

#[test]
fn unbounded_hibe_auto_gen_test_207() {
   let k = 2;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "tm.z5.7g.ze.CC.BV.Vk.fS.5l.7R.3l.1V.HL.rl.nw.Sw.Yk.hx.07.PL.if.Xv.HG.2T.o1.qo.RP.eY.N3.xz.Wy.at.83.Yk.Qz.Os.7e.e3.iT.iC.D0.Eo.0J.JJ.nP.7x.WR.zh", "tm.z5.7g.ze.CC.BV.Vk.fS.5l.7R.3l.1V.HL.rl.nw.Sw.Yk.hx.07.PL.if.Xv.HG.2T.o1.qo.RP.eY.N3.xz.Wy.at.83.Yk.Qz.Os.7e.e3.iT.iC.D0.Eo.0J.JJ.nP.7x.WR.zh.qM.Kf");
}

#[test]
fn unbounded_hibe_auto_gen_test_208() {
   let k = 2;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "zF.BK.XF.gG.LL.Ag.s3.FU.3P.Bz.bl.bK.DX.dY.Zm.9T.Mi.JT.E4.ip.oo.SL.Bk.yM.IO.Xm.XP.CD.Hw.fi.J1.O8.qm.CS.Rb.su.zj.Wy.7O.pL.zl.CP.Sk.ur.PT.C9.YA.xJ.TP", "zF.BK.XF.gG.LL.Ag.s3.FU.3P.Bz.bl.bK.DX.dY.Zm.9T.Mi.JT.E4.ip.oo.SL.Bk.yM.IO.Xm.XP.CD.Hw.fi.J1.O8.qm.CS.Rb.su.zj.Wy.7O.pL.zl.CP.Sk.ur.PT.C9.YA.xJ.TP.Kx");
}

#[test]
fn unbounded_hibe_auto_gen_test_209() {
   let k = 2;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Xs.nB.Kj.Zx.c0.NU.rD.73.V4.IY.pe.6u.0v.QJ.DF.xU.Ti.DD.vI.cD.7I.gN.tq.V9.qR.gv.Jx.u5.Ps.yT.tx.zj.5R.lB.Ld.fF.tY.Hl.8n.Mp.h6.pZ.68.Gn.SS.Ec.qi.R2.x0.cK", "Xs.nB.Kj.Zx.c0.NU.rD.73.V4.IY.pe.6u.0v.QJ.DF.xU.Ti.DD.vI.cD.7I.gN.tq.V9.qR.gv.Jx.u5.Ps.yT.tx.zj.5R.lB.Ld.fF.tY.Hl.8n.Mp.h6.pZ.68.Gn.SS.Ec.qi.R2.x0.cK");
}

#[test]
fn unbounded_hibe_auto_gen_test_210() {
   let k = 2;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "to", "to.oH.4Q.EO.Rq.ZM.Uz.zK.Ir.7H.ZB.eU.Am.Ei.48.b2.6Q.aC.IR.G7.jA.ra.ik.NU.W7.pS.YZ.iy.1b.iE.Yf.UF.In.IE.CM.el.XA.Xh.Be.5V.EO.Zv.uJ.qV.uV.Ja.pS.VX.Ob.3D.c4.Qj.8d.hm.BJ.go.qX.AR.Au.rb.XI.P8.vw.uk.kr.e2.SI.M6.mH.KX.AW.Yt.ep.Mc.W2.x5.Ow.r1.14.al.kE.es.0D.Jf.vU.j3.KU.nu.UC.or.dk.aI.DK.ES.gH.dz.kC.xL.pM.x8");
}

#[test]
fn unbounded_hibe_auto_gen_test_211() {
   let k = 2;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "3y.FF", "3y.FF.PW.z1.lz.Kv.qK.pf.Dk.sy.PR.1A.46.pQ.WI.CI.ye.pg.nl.XD.1w.iH.0i.8z.un.ZQ.mC.mW.6V.6R.kt.ZZ.pv.C8.5b.C4.C0.SU.wf.dy.gC.AR.eL.SV.sV.5l.s3.sO.Qx.Wx.jf.1C.Xb.1j.Lm.2h.2X.te.X2.Ty.2y.8T.Hv.AG.me.Pe.Oo.O9.Uw.KR.Iu.f7.81.Bq.QO.ca.Y7.ti.UX.mj.kJ.5a.AO.p3.Y8.7x.G6.Ps.I5.WS.dh.ka.U8.Wv.N1.ZB.Kw.g5.gR.42");
}

#[test]
fn unbounded_hibe_auto_gen_test_212() {
   let k = 2;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "9E.en.yD.wW.AP.22.3c.vZ.kS.UD.sv.BA.KD.85.OE.CQ.0t.Zg.eA.Jh.sk.vp.ql.sW.8q", "9E.en.yD.wW.AP.22.3c.vZ.kS.UD.sv.BA.KD.85.OE.CQ.0t.Zg.eA.Jh.sk.vp.ql.sW.8q.Wa.h1.5R.i9.k4.EN.hj.aI.Ba.XH.iU.cj.J1.nr.Z4.hF.39.90.5x.tF.sE.jR.wc.Kd.IT.x4.r2.I7.bC.i3.A7.ND.1Z.ZW.96.SD.HU.Sc.a9.Y7.4L.Jw.fb.8s.kn.IX.Br.2A.9w.VM.x6.vj.fR.9m.9Q.f7.Ae.zY.gw.7h.L0.fc.7G.oi.F6.e3.uu.HQ.MT.CV.1B.XE.hb.n3.XR");
}

#[test]
fn unbounded_hibe_auto_gen_test_213() {
   let k = 2;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Jt.oO.rA.zC.NG.Vm.xA.Xk.6l.x2.Pr.jW.zw.ca.g4.1g.Nd.TI.l2.MI.bQ.m8.DA.jb.SH.Bh.lE.ZI.ey.sV.kH.QT.ii.P3.dH.zV.O3.kZ.ks.20.Ke.iZ.cs.Gr.r4.c3.M6.RW.XO.aY", "Jt.oO.rA.zC.NG.Vm.xA.Xk.6l.x2.Pr.jW.zw.ca.g4.1g.Nd.TI.l2.MI.bQ.m8.DA.jb.SH.Bh.lE.ZI.ey.sV.kH.QT.ii.P3.dH.zV.O3.kZ.ks.20.Ke.iZ.cs.Gr.r4.c3.M6.RW.XO.aY.h0.R8.R4.gv.ST.qy.2v.EA.i5.3y.72.7e.8y.Oc.dl.GB.rC.Ee.22.B3.XR.h0.Kw.1v.QW.ME.Xl.wv.q6.Do.SO.pX.gk.bd.Cz.mA.t3.Uu.ct.Xy.VR.NJ.89.KD.nz.S7.UN.gH.AC.Se");
}

#[test]
fn unbounded_hibe_auto_gen_test_214() {
   let k = 2;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "f0.5B.ZO.tL.t7.Aj.tB.3u.Ve.d7.a7.wS.qD.Ec.AJ.iW.yn.7e.rD.58.12.io.pq.iv.5d.A7.Qm.GP.KG.Hq.zT.Lj.Rm.7f.re.SE.UV.OJ.ZO.ev.4S.5y.90.gV.TX.ZO.5q.0x.qM.xg.hu.ly.1h.QL.Ts.WZ.j3.0b.pJ.zk.WF.aQ.65.lo.4p.az.uA.um.7o.5H.QM.EA.BO.k7.HZ", "f0.5B.ZO.tL.t7.Aj.tB.3u.Ve.d7.a7.wS.qD.Ec.AJ.iW.yn.7e.rD.58.12.io.pq.iv.5d.A7.Qm.GP.KG.Hq.zT.Lj.Rm.7f.re.SE.UV.OJ.ZO.ev.4S.5y.90.gV.TX.ZO.5q.0x.qM.xg.hu.ly.1h.QL.Ts.WZ.j3.0b.pJ.zk.WF.aQ.65.lo.4p.az.uA.um.7o.5H.QM.EA.BO.k7.HZ.lU.Sq.eH.bk.Mo.GB.pp.RS.Vj.D4.3I.xW.0P.XR.6R.Ei.QO.Xu.my.4b.HH.Ln.0D.HI.b0");
}

#[test]
fn unbounded_hibe_auto_gen_test_215() {
   let k = 2;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "b4.iT.wG.Px.TK.9Y.q5.ki.dx.pa.Lh.VY.9o.r8.X2.2X.ja.jF.bG.nc.tJ.35.Wk.t8.kU.Ed.nj.yw.Qq.Ra.rf.Y8.p3.Ht.aX.hW.OJ.Ry.vE.DD.ux.82.Bu.fK.a6.r2.wI.uU.4t.0N.o8.wy.o9.fa.i8.EU.w1.gP.Rf.aS.5W.ZC.eI.aw.5x.6D.Is.Hj.0y.CZ.wD.gC.na.dY.eJ.i1.bz.s0.Nx.hi.7J.oq.ct.ZT.kK.oT.L0.TB.eU.nY.Cn.mm.Uo.JK.EJ.wX.bY.SA", "b4.iT.wG.Px.TK.9Y.q5.ki.dx.pa.Lh.VY.9o.r8.X2.2X.ja.jF.bG.nc.tJ.35.Wk.t8.kU.Ed.nj.yw.Qq.Ra.rf.Y8.p3.Ht.aX.hW.OJ.Ry.vE.DD.ux.82.Bu.fK.a6.r2.wI.uU.4t.0N.o8.wy.o9.fa.i8.EU.w1.gP.Rf.aS.5W.ZC.eI.aw.5x.6D.Is.Hj.0y.CZ.wD.gC.na.dY.eJ.i1.bz.s0.Nx.hi.7J.oq.ct.ZT.kK.oT.L0.TB.eU.nY.Cn.mm.Uo.JK.EJ.wX.bY.SA.Qe.Fb");
}

#[test]
fn unbounded_hibe_auto_gen_test_216() {
   let k = 2;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "j1.UE.Vw.fa.LS.8s.Lm.Jd.uC.H8.CP.NQ.tS.F2.4i.tj.cB.Ko.30.AT.SD.TZ.Io.Z6.Kg.nw.bS.4V.4x.V3.nb.CK.YC.1p.Vh.q5.f8.hp.Z8.fz.q4.oc.q0.2V.Z0.cm.3N.5c.Bg.CX.5W.m4.1c.F1.qY.5F.SC.MB.Fj.uM.YN.cm.tx.jJ.rX.2A.qQ.uK.kd.D0.fm.3c.dw.Va.Hh.TD.Xy.vG.91.W0.Ss.Gh.EH.TQ.xm.Sa.33.Wo.2V.Bw.Tj.Z0.b6.m7.0R.qA.nk.qU.5H", "j1.UE.Vw.fa.LS.8s.Lm.Jd.uC.H8.CP.NQ.tS.F2.4i.tj.cB.Ko.30.AT.SD.TZ.Io.Z6.Kg.nw.bS.4V.4x.V3.nb.CK.YC.1p.Vh.q5.f8.hp.Z8.fz.q4.oc.q0.2V.Z0.cm.3N.5c.Bg.CX.5W.m4.1c.F1.qY.5F.SC.MB.Fj.uM.YN.cm.tx.jJ.rX.2A.qQ.uK.kd.D0.fm.3c.dw.Va.Hh.TD.Xy.vG.91.W0.Ss.Gh.EH.TQ.xm.Sa.33.Wo.2V.Bw.Tj.Z0.b6.m7.0R.qA.nk.qU.5H.3z");
}

#[test]
fn unbounded_hibe_auto_gen_test_217() {
   let k = 2;
   let gamma = 128;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "0f.Ob.51.35.VJ.KB.Bs.yZ.PG.F6.wS.Oi.q7.mj.B1.UV.Uo.tO.QQ.Ek.wH.f4.Bg.1D.ZJ.0H.lX.z3.Qe.PT.kD.YW.pk.px.Cf.TA.XV.P9.2c.JT.a3.ye.cN.DB.vf.3t.nC.sT.bt.hL.6o.F4.Dn.it.wR.zR.Df.IM.nG.i1.gI.DB.nq.y3.Ps.F7.ze.xS.Ty.Ww.7R.n5.QY.9m.0v.lx.Oo.jo.wu.WT.Ue.eN.gY.qA.ZQ.UT.66.Ls.VO.ij.d3.J8.UH.Sf.O3.B0.zP.Wd.OO.pS", "0f.Ob.51.35.VJ.KB.Bs.yZ.PG.F6.wS.Oi.q7.mj.B1.UV.Uo.tO.QQ.Ek.wH.f4.Bg.1D.ZJ.0H.lX.z3.Qe.PT.kD.YW.pk.px.Cf.TA.XV.P9.2c.JT.a3.ye.cN.DB.vf.3t.nC.sT.bt.hL.6o.F4.Dn.it.wR.zR.Df.IM.nG.i1.gI.DB.nq.y3.Ps.F7.ze.xS.Ty.Ww.7R.n5.QY.9m.0v.lx.Oo.jo.wu.WT.Ue.eN.gY.qA.ZQ.UT.66.Ls.VO.ij.d3.J8.UH.Sf.O3.B0.zP.Wd.OO.pS");
}

#[test]
fn unbounded_hibe_auto_gen_test_218() {
   let k = 2;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "vq", "vq");
}

#[test]
fn unbounded_hibe_auto_gen_test_219() {
   let k = 2;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "BR", "BR.fe");
}

#[test]
fn unbounded_hibe_auto_gen_test_220() {
   let k = 2;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "sO.pt", "sO.pt");
}

#[test]
fn unbounded_hibe_auto_gen_test_221() {
   let k = 2;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "hT", "hT.DV.eu.OI.Dk");
}

#[test]
fn unbounded_hibe_auto_gen_test_222() {
   let k = 2;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "AB.ES", "AB.ES.VR.8h.Bu");
}

#[test]
fn unbounded_hibe_auto_gen_test_223() {
   let k = 2;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "9q.yZ.SO", "9q.yZ.SO.9O.js");
}

#[test]
fn unbounded_hibe_auto_gen_test_224() {
   let k = 2;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Kn.S8.qT.bh", "Kn.S8.qT.bh.hl");
}

#[test]
fn unbounded_hibe_auto_gen_test_225() {
   let k = 2;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "0L.34.cp.t1.Tj", "0L.34.cp.t1.Tj");
}

#[test]
fn unbounded_hibe_auto_gen_test_226() {
   let k = 2;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "wl", "wl.bI.eY.nB.Gk.yb.iT.Nn.tM.eX");
}

#[test]
fn unbounded_hibe_auto_gen_test_227() {
   let k = 2;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Ng.Lz", "Ng.Lz.Iq.O6.zR.jF.HA.kl.rL.m5");
}

#[test]
fn unbounded_hibe_auto_gen_test_228() {
   let k = 2;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "4s.7y.vF.Zc.5X", "4s.7y.vF.Zc.5X.f6.E0.pU.Al.iP");
}

#[test]
fn unbounded_hibe_auto_gen_test_229() {
   let k = 2;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Hl.pf.66.pB.XT.B4.an", "Hl.pf.66.pB.XT.B4.an.d3.LN.kY");
}

#[test]
fn unbounded_hibe_auto_gen_test_230() {
   let k = 2;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "3H.gs.HP.lX.gE.8c.c6.qU", "3H.gs.HP.lX.gE.8c.c6.qU.rP.X9");
}

#[test]
fn unbounded_hibe_auto_gen_test_231() {
   let k = 2;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "yH.kb.Mg.ls.tc.Yu.VU.zb.oJ", "yH.kb.Mg.ls.tc.Yu.VU.zb.oJ.fI");
}

#[test]
fn unbounded_hibe_auto_gen_test_232() {
   let k = 2;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "4O.q5.9r.SK.al.bM.51.3n.gI.GO", "4O.q5.9r.SK.al.bM.51.3n.gI.GO");
}

#[test]
fn unbounded_hibe_auto_gen_test_233() {
   let k = 2;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "G5", "G5.cJ.UB.ib.Fo.mc.SA.KQ.iv.St.1T.Ek.K6.eq.zp.bu.wR.Ge.uc.KP.Pa.Ma.Ng.Uw.Y9.9Y.oo.7q.gG.Sd.Ow.1E.JB.f2.Ij.R4.Nm.th.d9.6b.lV.OH.B9.T0.fg.ad.Fl.aA.f8.rS");
}

#[test]
fn unbounded_hibe_auto_gen_test_234() {
   let k = 2;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "aI.D6", "aI.D6.bL.Y7.gR.Uk.gS.ug.sP.0i.Dj.SY.W7.iZ.wt.98.vo.bg.QY.OF.WZ.CP.NU.TB.Kz.5v.SA.Fm.Fo.J9.3d.H6.lO.RJ.CG.ZQ.It.VH.yv.IB.gh.PZ.TV.0h.Id.Oy.qG.BG.l2.Vw");
}

#[test]
fn unbounded_hibe_auto_gen_test_235() {
   let k = 2;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "lW.Jk.a0.EB.Sz.wI.tQ.EG.jv.Wy.H5.Te", "lW.Jk.a0.EB.Sz.wI.tQ.EG.jv.Wy.H5.Te.oq.wH.Pj.sr.UK.5w.Mx.2h.wG.q2.wk.cN.mV.EC.7K.DB.zi.Hr.vH.Vm.du.Ld.VQ.aP.Ob.h3.ai.y6.1Y.74.w5.9S.VW.Zd.Z4.5U.Bf.7o");
}

#[test]
fn unbounded_hibe_auto_gen_test_236() {
   let k = 2;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "bp.B0.7E.Uj.YF.vF.bH.CD.um.jb.Y3.IH.Zd.MT.zK.A1.33.T3.Z3.Vi.WS.03.zT.qX.jV", "bp.B0.7E.Uj.YF.vF.bH.CD.um.jb.Y3.IH.Zd.MT.zK.A1.33.T3.Z3.Vi.WS.03.zT.qX.jV.ep.Ee.Gq.Ta.Ji.gq.lw.As.Tb.bW.2C.H6.oL.8X.wK.dg.x4.a0.qD.Az.fy.cw.Lm.Dx.Y0");
}

#[test]
fn unbounded_hibe_auto_gen_test_237() {
   let k = 2;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "bU.W4.Fe.xU.Mj.pp.Zg.Gp.f3.Ro.sH.mm.qG.HM.tO.6Z.zw.CM.Iv.Ok.vL.Xu.W9.uG.SH.Xs.46.xS.NP.ae.pC.Xz.2z.yK.HO.Cl.Wo", "bU.W4.Fe.xU.Mj.pp.Zg.Gp.f3.Ro.sH.mm.qG.HM.tO.6Z.zw.CM.Iv.Ok.vL.Xu.W9.uG.SH.Xs.46.xS.NP.ae.pC.Xz.2z.yK.HO.Cl.Wo.BO.10.xG.D5.fa.Wh.lp.pM.DW.I5.xN.Gt.Oe");
}

#[test]
fn unbounded_hibe_auto_gen_test_238() {
   let k = 2;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "5V.6w.h1.Pq.3T.Eh.IX.yB.Tl.fP.lM.el.60.gU.z5.08.IC.jo.p2.WX.CZ.Of.yW.IY.q2.EH.z9.Yj.0E.aX.L4.Xh.6j.w8.OF.fI.iV.UU.EH.yV.wI.J8.IU.Jk.a6.ZP.ag.Dj", "5V.6w.h1.Pq.3T.Eh.IX.yB.Tl.fP.lM.el.60.gU.z5.08.IC.jo.p2.WX.CZ.Of.yW.IY.q2.EH.z9.Yj.0E.aX.L4.Xh.6j.w8.OF.fI.iV.UU.EH.yV.wI.J8.IU.Jk.a6.ZP.ag.Dj.3l.Dz");
}

#[test]
fn unbounded_hibe_auto_gen_test_239() {
   let k = 2;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "jh.JM.kl.jI.aq.iM.HX.9R.Xh.oK.Kr.IJ.GP.Er.F6.P8.Oq.iA.du.E5.Si.5o.nU.gB.9w.ZC.1J.Qe.4o.pY.wm.7X.sN.zJ.BP.0h.Hq.Gs.0L.Ug.2V.eV.IQ.yN.uf.cz.5V.dG.Jo", "jh.JM.kl.jI.aq.iM.HX.9R.Xh.oK.Kr.IJ.GP.Er.F6.P8.Oq.iA.du.E5.Si.5o.nU.gB.9w.ZC.1J.Qe.4o.pY.wm.7X.sN.zJ.BP.0h.Hq.Gs.0L.Ug.2V.eV.IQ.yN.uf.cz.5V.dG.Jo.o4");
}

#[test]
fn unbounded_hibe_auto_gen_test_240() {
   let k = 2;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "1O.DC.5U.ZQ.iw.1Q.nU.ZB.ET.A0.u4.dV.BR.tk.UE.MQ.WR.fB.Rr.rT.58.hg.PS.Ob.fD.nP.6d.k5.iX.j7.Lx.UL.U1.wE.FA.CB.ik.TP.2W.sV.6k.Bu.bS.n9.v9.6y.pg.ex.Tc.i4", "1O.DC.5U.ZQ.iw.1Q.nU.ZB.ET.A0.u4.dV.BR.tk.UE.MQ.WR.fB.Rr.rT.58.hg.PS.Ob.fD.nP.6d.k5.iX.j7.Lx.UL.U1.wE.FA.CB.ik.TP.2W.sV.6k.Bu.bS.n9.v9.6y.pg.ex.Tc.i4");
}

#[test]
fn unbounded_hibe_auto_gen_test_241() {
   let k = 2;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "85", "85.Gg.r3.T2.Hd.uR.oC.fJ.mZ.pL.Ip.Ex.Hk.7Z.z1.1w.0q.9I.47.LK.CS.Ny.7S.Zl.hR.X4.yd.IG.p4.7x.KF.J3.uh.l3.J2.pw.iP.rM.98.Zg.B0.Zv.Im.tW.Aw.vf.Ph.h6.YY.Xt.6K.pW.xC.qZ.PX.en.As.6q.m9.fd.fh.T1.Ur.3K.hv.af.ng.ld.xN.Lb.jf.Na.da.Oo.cn.Fy.Ju.ii.B4.lz.aV.YB.T9.QH.5z.NG.bz.sx.FB.1R.d7.BY.FH.M3.ii.6C.c9.LJ.Pd.pV");
}

#[test]
fn unbounded_hibe_auto_gen_test_242() {
   let k = 2;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "y0.Si", "y0.Si.Dx.Vc.5a.nl.4s.f9.ae.1w.Dg.Os.Ta.sb.eT.UK.lF.Eq.dP.og.5K.YE.0J.8M.Rf.j7.wM.uS.V7.2Q.QD.5Q.am.rm.CI.Ed.TE.GW.TI.MI.yG.Xe.Gg.lI.Bo.2u.W3.rt.0v.7K.cy.xD.Hc.QK.rE.cE.Lz.DH.9K.YI.sv.kh.Y0.yc.NB.7d.Ug.J1.F3.Gi.MQ.GW.4o.vi.ia.Dc.dQ.eN.iM.Qi.gt.gI.Sb.E6.SE.6V.6d.rl.Ot.Dc.Wx.Wc.pU.Ih.mP.lR.XO.AD.Bl.Z1");
}

#[test]
fn unbounded_hibe_auto_gen_test_243() {
   let k = 2;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "in.IL.jI.uy.Px.mc.kl.ML.Aa.mx.3d.NM.ie.2a.sZ.2e.sW.Gm.cX.mu.30.fM.uU.1D.Yq", "in.IL.jI.uy.Px.mc.kl.ML.Aa.mx.3d.NM.ie.2a.sZ.2e.sW.Gm.cX.mu.30.fM.uU.1D.Yq.YG.DO.3Z.1k.5u.dH.v6.4K.nP.uC.Tf.Ok.y0.gT.xh.Vj.ue.2w.p8.5p.AN.C6.oI.fp.uo.A1.I0.sp.CQ.6P.x2.5l.Zw.S9.fN.KD.44.lV.oN.3R.Hj.Bm.pb.vM.WT.Mu.er.dS.WP.sz.f3.B2.yf.nM.2u.Tt.K6.sr.Eq.Mv.5d.Nu.7a.fC.JZ.xl.3e.tZ.jV.rD.pH.XR.au.nE.XU");
}

#[test]
fn unbounded_hibe_auto_gen_test_244() {
   let k = 2;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Ex.as.kJ.4Z.zU.d0.qt.CI.nY.FB.tX.dx.KC.j1.Nn.F7.Rj.NF.h6.My.sJ.gt.rI.1g.JU.wP.h2.Tj.pa.17.gs.Dy.Ui.OM.zH.Sf.6u.nd.cj.oU.Uc.CJ.KF.Ji.Hn.Mi.0F.AS.G6.R6", "Ex.as.kJ.4Z.zU.d0.qt.CI.nY.FB.tX.dx.KC.j1.Nn.F7.Rj.NF.h6.My.sJ.gt.rI.1g.JU.wP.h2.Tj.pa.17.gs.Dy.Ui.OM.zH.Sf.6u.nd.cj.oU.Uc.CJ.KF.Ji.Hn.Mi.0F.AS.G6.R6.e9.Vj.lz.ab.UX.gr.km.Z4.rf.qZ.E3.2U.xi.QU.qb.Gp.i7.vv.jc.9U.Jd.sE.OP.ly.SV.gu.fB.xt.GF.fe.pp.OM.7W.Lk.i7.qK.qx.Gy.ox.e0.5j.NX.CQ.t1.Z6.Z1.Lr.R7.kv.gf");
}

#[test]
fn unbounded_hibe_auto_gen_test_245() {
   let k = 2;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "wz.tX.hO.Dv.Xr.mH.SO.yq.A0.1x.x0.ai.QO.gD.Ak.6Z.rQ.zP.41.OW.dX.Fn.FV.y6.Qy.oZ.QA.p2.ep.2y.Ws.Wc.bC.LW.Xt.uL.Nd.DY.sl.Rp.CM.pm.UF.z6.iK.3q.Om.Ls.SJ.rg.AK.qB.i1.CY.XK.vP.Fj.ez.ct.Wm.Ov.Tb.cC.My.wM.Du.bY.cr.BG.Kq.p0.y7.NW.Ps.QH", "wz.tX.hO.Dv.Xr.mH.SO.yq.A0.1x.x0.ai.QO.gD.Ak.6Z.rQ.zP.41.OW.dX.Fn.FV.y6.Qy.oZ.QA.p2.ep.2y.Ws.Wc.bC.LW.Xt.uL.Nd.DY.sl.Rp.CM.pm.UF.z6.iK.3q.Om.Ls.SJ.rg.AK.qB.i1.CY.XK.vP.Fj.ez.ct.Wm.Ov.Tb.cC.My.wM.Du.bY.cr.BG.Kq.p0.y7.NW.Ps.QH.JZ.IZ.H9.98.ua.jJ.8v.Q1.lp.zh.Dr.Zy.Hu.xO.kP.HF.nz.5w.6P.nR.Vn.xe.S6.Da.WX");
}

#[test]
fn unbounded_hibe_auto_gen_test_246() {
   let k = 2;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "hU.Yk.s2.QJ.iu.rR.jM.Vk.UN.aF.59.kR.Ev.7C.YH.iu.xi.tu.s4.Nm.yQ.hA.wJ.OB.DV.nd.aW.2W.f3.tQ.v7.SQ.9D.ZT.Wn.Wr.Mj.WW.oI.Af.lq.1d.Qu.B0.yh.jb.y7.P3.VJ.Po.Q8.HJ.JW.zG.km.9B.l6.UV.B0.em.Z9.bh.Jl.yM.sr.nM.J2.cv.6m.1h.i4.eM.MB.K1.jT.aT.aU.s0.9S.Pz.SR.v0.i9.B6.F6.K2.mz.oz.lD.Mz.U6.4G.88.dt.jI.0G.3N.1t", "hU.Yk.s2.QJ.iu.rR.jM.Vk.UN.aF.59.kR.Ev.7C.YH.iu.xi.tu.s4.Nm.yQ.hA.wJ.OB.DV.nd.aW.2W.f3.tQ.v7.SQ.9D.ZT.Wn.Wr.Mj.WW.oI.Af.lq.1d.Qu.B0.yh.jb.y7.P3.VJ.Po.Q8.HJ.JW.zG.km.9B.l6.UV.B0.em.Z9.bh.Jl.yM.sr.nM.J2.cv.6m.1h.i4.eM.MB.K1.jT.aT.aU.s0.9S.Pz.SR.v0.i9.B6.F6.K2.mz.oz.lD.Mz.U6.4G.88.dt.jI.0G.3N.1t.eC.kp");
}

#[test]
fn unbounded_hibe_auto_gen_test_247() {
   let k = 2;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "Qd.VH.xG.g6.Ex.dp.up.81.Dt.lK.Zc.CP.95.X3.oH.Gf.4w.Kh.2U.aL.0m.lA.fz.UO.2o.4y.iQ.Lc.NJ.jl.0O.pT.2h.k4.Y4.pq.tS.0j.6K.MM.yd.zr.53.Nh.6j.Jr.XI.Gn.HL.N8.wO.ya.Ai.Td.WJ.DS.A7.FC.8s.Lq.1P.Dl.nL.7n.4W.3m.hB.NB.jI.XJ.hq.gC.RP.El.PG.Rv.33.rl.YL.iG.iK.um.26.oW.nL.TJ.A8.bk.Yr.oK.hn.Gs.5M.3p.K1.Or.ic.tR.qL", "Qd.VH.xG.g6.Ex.dp.up.81.Dt.lK.Zc.CP.95.X3.oH.Gf.4w.Kh.2U.aL.0m.lA.fz.UO.2o.4y.iQ.Lc.NJ.jl.0O.pT.2h.k4.Y4.pq.tS.0j.6K.MM.yd.zr.53.Nh.6j.Jr.XI.Gn.HL.N8.wO.ya.Ai.Td.WJ.DS.A7.FC.8s.Lq.1P.Dl.nL.7n.4W.3m.hB.NB.jI.XJ.hq.gC.RP.El.PG.Rv.33.rl.YL.iG.iK.um.26.oW.nL.TJ.A8.bk.Yr.oK.hn.Gs.5M.3p.K1.Or.ic.tR.qL.9e");
}

#[test]
fn unbounded_hibe_auto_gen_test_248() {
   let k = 2;
   let gamma = 256;
   let scheme = UnboundedHIBE::new(k, gamma);
   test_hibe_decrypt_ok(scheme, "fn.hF.Lb.l9.ML.6L.Za.Fv.HZ.cU.Eo.j9.Kx.eb.nx.S7.Hd.P8.qX.pY.bs.es.wa.pv.fI.P6.Sq.F2.69.0L.rW.Dd.vU.0F.8e.k8.Or.Kq.bj.Lu.SK.E5.8u.SI.ZB.hW.uo.3P.Zk.9K.P4.pf.Qr.CN.uv.xD.ev.xg.ie.NA.OV.xz.gA.L0.or.8X.6S.Jj.3U.3H.NQ.bo.FD.bA.Ji.VL.4i.I4.9q.Ra.0u.PZ.pY.V8.mg.56.AH.nU.8p.ld.O0.Wy.zQ.Kk.dn.sk.Hn.HQ.3I.1C", "fn.hF.Lb.l9.ML.6L.Za.Fv.HZ.cU.Eo.j9.Kx.eb.nx.S7.Hd.P8.qX.pY.bs.es.wa.pv.fI.P6.Sq.F2.69.0L.rW.Dd.vU.0F.8e.k8.Or.Kq.bj.Lu.SK.E5.8u.SI.ZB.hW.uo.3P.Zk.9K.P4.pf.Qr.CN.uv.xD.ev.xg.ie.NA.OV.xz.gA.L0.or.8X.6S.Jj.3U.3H.NQ.bo.FD.bA.Ji.VL.4i.I4.9q.Ra.0u.PZ.pY.V8.mg.56.AH.nU.8p.ld.O0.Wy.zQ.Kk.dn.sk.Hn.HQ.3I.1C");
}

#[test]
fn unbounded_hibe_auto_gen_test_249() {
    let k = 1;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "yy",
         "yy.3q",
         vec![String::from("3q")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_250() {
    let k = 1;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "0e",
         "0e.Uc.mp.Al.qE",
         vec![String::from("Uc"), String::from("mp"), String::from("Al"), String::from("qE")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_251() {
    let k = 1;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "I0.E8",
         "I0.E8.M2.e8.A7",
         vec![String::from("M2"), String::from("e8"), String::from("A7")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_252() {
    let k = 1;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Xi.YB.fw",
         "Xi.YB.fw.UK.ti",
         vec![String::from("UK"), String::from("ti")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_253() {
    let k = 1;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "9K.mV.Bp.dE",
         "9K.mV.Bp.dE.gc",
         vec![String::from("gc")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_254() {
    let k = 1;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "NI",
         "NI.Sx.9v.QA.uP.ow.qw.HU.Tf.cy",
         vec![String::from("Sx"), String::from("9v"), String::from("QA"), String::from("uP"), String::from("ow"), String::from("qw"), String::from("HU"), String::from("Tf"), String::from("cy")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_255() {
    let k = 1;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Oj.v7",
         "Oj.v7.g9.I4.MY.7Q.X5.3e.Bu.Qe",
         vec![String::from("g9"), String::from("I4"), String::from("MY"), String::from("7Q"), String::from("X5"), String::from("3e"), String::from("Bu"), String::from("Qe")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_256() {
    let k = 1;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "r8.k7.mr.Ui.ZW",
         "r8.k7.mr.Ui.ZW.oR.o7.Wh.7L.NM",
         vec![String::from("oR"), String::from("o7"), String::from("Wh"), String::from("7L"), String::from("NM")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_257() {
    let k = 1;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "zh.4g.bp.3E.6m.eJ.HP",
         "zh.4g.bp.3E.6m.eJ.HP.tc.Jk.J3",
         vec![String::from("tc"), String::from("Jk"), String::from("J3")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_258() {
    let k = 1;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "ab.jb.pE.d1.aJ.8p.Ts.MF",
         "ab.jb.pE.d1.aJ.8p.Ts.MF.lB.rk",
         vec![String::from("lB"), String::from("rk")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_259() {
    let k = 1;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "MR.AL.en.zX.2e.fB.g8.y1.1U",
         "MR.AL.en.zX.2e.fB.g8.y1.1U.gk",
         vec![String::from("gk")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_260() {
    let k = 1;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Ts",
         "Ts.Wj.AX.jL.bj.I5.mT.co.PR.Vu.Md.wD.ql.Lt.pe.Qj.Sh.sL.uZ.vQ.mK.10.2X.ZR.Oo.Kp.HF.Gp.9L.Am.DU.1N.OM.3W.75.uq.0k.8E.tq.PW.qY.XU.sZ.jh.8e.m5.mn.6Y.Qh.SM",
         vec![String::from("Wj"), String::from("AX"), String::from("jL"), String::from("bj"), String::from("I5"), String::from("mT"), String::from("co"), String::from("PR"), String::from("Vu"), String::from("Md"), String::from("wD"), String::from("ql"), String::from("Lt"), String::from("pe"), String::from("Qj"), String::from("Sh"), String::from("sL"), String::from("uZ"), String::from("vQ"), String::from("mK"), String::from("10"), String::from("2X"), String::from("ZR"), String::from("Oo"), String::from("Kp"), String::from("HF"), String::from("Gp"), String::from("9L"), String::from("Am"), String::from("DU"), String::from("1N"), String::from("OM"), String::from("3W"), String::from("75"), String::from("uq"), String::from("0k"), String::from("8E"), String::from("tq"), String::from("PW"), String::from("qY"), String::from("XU"), String::from("sZ"), String::from("jh"), String::from("8e"), String::from("m5"), String::from("mn"), String::from("6Y"), String::from("Qh"), String::from("SM")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_261() {
    let k = 1;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "jB.tq",
         "jB.tq.Xz.OD.MD.aw.EL.WD.en.q0.z8.IP.qL.gr.c1.HG.2T.OE.59.dq.rJ.Gx.cw.Ml.Vm.HI.RT.Jh.pk.Bd.I3.Eh.Zj.pE.nN.Ny.Zt.tO.2u.KE.s7.s5.sB.E9.sz.Ml.ur.y0.jh.N5",
         vec![String::from("Xz"), String::from("OD"), String::from("MD"), String::from("aw"), String::from("EL"), String::from("WD"), String::from("en"), String::from("q0"), String::from("z8"), String::from("IP"), String::from("qL"), String::from("gr"), String::from("c1"), String::from("HG"), String::from("2T"), String::from("OE"), String::from("59"), String::from("dq"), String::from("rJ"), String::from("Gx"), String::from("cw"), String::from("Ml"), String::from("Vm"), String::from("HI"), String::from("RT"), String::from("Jh"), String::from("pk"), String::from("Bd"), String::from("I3"), String::from("Eh"), String::from("Zj"), String::from("pE"), String::from("nN"), String::from("Ny"), String::from("Zt"), String::from("tO"), String::from("2u"), String::from("KE"), String::from("s7"), String::from("s5"), String::from("sB"), String::from("E9"), String::from("sz"), String::from("Ml"), String::from("ur"), String::from("y0"), String::from("jh"), String::from("N5")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_262() {
    let k = 1;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "66.Id.Jj.sM.f2.DM.xh.Il.AJ.vz.Tk.x4",
         "66.Id.Jj.sM.f2.DM.xh.Il.AJ.vz.Tk.x4.eh.4m.5Q.Wj.q2.hp.O5.p2.Nu.5l.yV.kq.Jq.Rr.wi.LM.vo.ao.gO.tj.Dt.4m.7X.5a.mh.u1.hD.qT.Ue.z4.DX.VQ.LU.7t.fs.Pf.Vn.RV",
         vec![String::from("eh"), String::from("4m"), String::from("5Q"), String::from("Wj"), String::from("q2"), String::from("hp"), String::from("O5"), String::from("p2"), String::from("Nu"), String::from("5l"), String::from("yV"), String::from("kq"), String::from("Jq"), String::from("Rr"), String::from("wi"), String::from("LM"), String::from("vo"), String::from("ao"), String::from("gO"), String::from("tj"), String::from("Dt"), String::from("4m"), String::from("7X"), String::from("5a"), String::from("mh"), String::from("u1"), String::from("hD"), String::from("qT"), String::from("Ue"), String::from("z4"), String::from("DX"), String::from("VQ"), String::from("LU"), String::from("7t"), String::from("fs"), String::from("Pf"), String::from("Vn"), String::from("RV")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_263() {
    let k = 1;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "2y.CR.QP.K5.Tm.bY.n9.AM.Rx.Qd.ew.VU.IT.Tc.Ps.Nb.aY.qj.S0.FZ.yv.bw.We.aT.tK",
         "2y.CR.QP.K5.Tm.bY.n9.AM.Rx.Qd.ew.VU.IT.Tc.Ps.Nb.aY.qj.S0.FZ.yv.bw.We.aT.tK.Yu.aR.M5.BP.LE.mi.xt.wu.2z.UR.Ha.vT.2M.uV.8z.ep.6Q.pp.Wi.1Z.DP.nr.0f.Jg.AS",
         vec![String::from("Yu"), String::from("aR"), String::from("M5"), String::from("BP"), String::from("LE"), String::from("mi"), String::from("xt"), String::from("wu"), String::from("2z"), String::from("UR"), String::from("Ha"), String::from("vT"), String::from("2M"), String::from("uV"), String::from("8z"), String::from("ep"), String::from("6Q"), String::from("pp"), String::from("Wi"), String::from("1Z"), String::from("DP"), String::from("nr"), String::from("0f"), String::from("Jg"), String::from("AS")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_264() {
    let k = 1;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Z7.im.j6.66.Dq.Y9.cI.Ja.6K.pS.Bw.tr.eE.Q2.Hv.kq.nj.NE.Jc.hl.gL.XY.gl.En.Mq.kk.O7.Pc.ni.eI.EH.Xt.Uq.eb.gW.CN.pC",
         "Z7.im.j6.66.Dq.Y9.cI.Ja.6K.pS.Bw.tr.eE.Q2.Hv.kq.nj.NE.Jc.hl.gL.XY.gl.En.Mq.kk.O7.Pc.ni.eI.EH.Xt.Uq.eb.gW.CN.pC.2k.rO.Fs.ed.T8.EO.Mz.x1.MR.QV.Rq.xx.4o",
         vec![String::from("2k"), String::from("rO"), String::from("Fs"), String::from("ed"), String::from("T8"), String::from("EO"), String::from("Mz"), String::from("x1"), String::from("MR"), String::from("QV"), String::from("Rq"), String::from("xx"), String::from("4o")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_265() {
    let k = 1;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "AV.tX.BP.6U.zm.3R.jE.0K.DE.1t.Dc.US.Z6.rt.Ot.fU.G3.p4.z0.6i.Dt.cm.vb.hg.7L.C7.Sp.CD.tR.4u.EG.2i.kB.Wd.oC.2T.AP.4t.9B.IN.WB.qz.Km.NG.24.2m.Cx.br",
         "AV.tX.BP.6U.zm.3R.jE.0K.DE.1t.Dc.US.Z6.rt.Ot.fU.G3.p4.z0.6i.Dt.cm.vb.hg.7L.C7.Sp.CD.tR.4u.EG.2i.kB.Wd.oC.2T.AP.4t.9B.IN.WB.qz.Km.NG.24.2m.Cx.br.6U.c1",
         vec![String::from("6U"), String::from("c1")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_266() {
    let k = 1;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Qq.Aw.Z9.m3.4l.2J.FJ.zq.Rw.Kw.7v.7O.Ts.Gf.Ot.2r.Ip.Rz.Wi.eX.fH.OB.zo.KY.os.lX.n2.ZN.Q2.ZL.Yj.mp.i8.jY.D4.rK.aL.rV.sY.dO.K0.gJ.c6.Lk.3J.N9.m7.CD.ou",
         "Qq.Aw.Z9.m3.4l.2J.FJ.zq.Rw.Kw.7v.7O.Ts.Gf.Ot.2r.Ip.Rz.Wi.eX.fH.OB.zo.KY.os.lX.n2.ZN.Q2.ZL.Yj.mp.i8.jY.D4.rK.aL.rV.sY.dO.K0.gJ.c6.Lk.3J.N9.m7.CD.ou.0V",
         vec![String::from("0V")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_267() {
    let k = 1;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "xK",
         "xK.QZ.Ae.19.cQ.t8.lu.q0.ej.bj.rP.tn.AJ.fS.rx.GG.wt.pu.vH.Iz.Fl.Sk.68.WO.Dg.2A.Gw.0q.IP.JI.Ab.EJ.IX.8A.Cv.QG.4V.pr.eG.mn.sy.cO.gb.B4.VJ.3e.TD.BD.Pu.Jy.Nh.pq.87.ge.0T.TM.AP.Q8.11.q9.L8.UU.dN.z6.DS.sb.hk.16.P0.K9.JB.cC.C1.wN.y2.lz.1i.wi.e0.aJ.su.sR.C0.2q.kU.Zl.5G.av.bi.pP.5Z.SV.9u.LC.Pg.il.tb.fe.JI.uy",
         vec![String::from("QZ"), String::from("Ae"), String::from("19"), String::from("cQ"), String::from("t8"), String::from("lu"), String::from("q0"), String::from("ej"), String::from("bj"), String::from("rP"), String::from("tn"), String::from("AJ"), String::from("fS"), String::from("rx"), String::from("GG"), String::from("wt"), String::from("pu"), String::from("vH"), String::from("Iz"), String::from("Fl"), String::from("Sk"), String::from("68"), String::from("WO"), String::from("Dg"), String::from("2A"), String::from("Gw"), String::from("0q"), String::from("IP"), String::from("JI"), String::from("Ab"), String::from("EJ"), String::from("IX"), String::from("8A"), String::from("Cv"), String::from("QG"), String::from("4V"), String::from("pr"), String::from("eG"), String::from("mn"), String::from("sy"), String::from("cO"), String::from("gb"), String::from("B4"), String::from("VJ"), String::from("3e"), String::from("TD"), String::from("BD"), String::from("Pu"), String::from("Jy"), String::from("Nh"), String::from("pq"), String::from("87"), String::from("ge"), String::from("0T"), String::from("TM"), String::from("AP"), String::from("Q8"), String::from("11"), String::from("q9"), String::from("L8"), String::from("UU"), String::from("dN"), String::from("z6"), String::from("DS"), String::from("sb"), String::from("hk"), String::from("16"), String::from("P0"), String::from("K9"), String::from("JB"), String::from("cC"), String::from("C1"), String::from("wN"), String::from("y2"), String::from("lz"), String::from("1i"), String::from("wi"), String::from("e0"), String::from("aJ"), String::from("su"), String::from("sR"), String::from("C0"), String::from("2q"), String::from("kU"), String::from("Zl"), String::from("5G"), String::from("av"), String::from("bi"), String::from("pP"), String::from("5Z"), String::from("SV"), String::from("9u"), String::from("LC"), String::from("Pg"), String::from("il"), String::from("tb"), String::from("fe"), String::from("JI"), String::from("uy")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_268() {
    let k = 1;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "9p.DX",
         "9p.DX.9K.Nj.dA.Ei.yO.Dq.c7.a4.9l.rO.lw.Ef.MU.Vi.aW.0I.16.e9.cD.zk.wA.PK.ds.Iq.IS.27.BL.Lj.Lk.zu.Ff.AJ.cG.re.B7.2v.TL.jy.wq.2Q.4C.x3.un.Ub.Mb.G4.7B.WX.hx.Jd.IU.PZ.li.8X.xf.oj.gv.Bd.IY.eL.Tn.mR.4c.MH.Zn.wz.r5.j3.w3.5F.KR.hj.ri.1m.gv.ye.pY.GK.tx.dT.rw.ap.20.V9.lj.95.N3.TF.fM.NK.jE.Ln.I5.oi.lk.8d.Qc.t3",
         vec![String::from("9K"), String::from("Nj"), String::from("dA"), String::from("Ei"), String::from("yO"), String::from("Dq"), String::from("c7"), String::from("a4"), String::from("9l"), String::from("rO"), String::from("lw"), String::from("Ef"), String::from("MU"), String::from("Vi"), String::from("aW"), String::from("0I"), String::from("16"), String::from("e9"), String::from("cD"), String::from("zk"), String::from("wA"), String::from("PK"), String::from("ds"), String::from("Iq"), String::from("IS"), String::from("27"), String::from("BL"), String::from("Lj"), String::from("Lk"), String::from("zu"), String::from("Ff"), String::from("AJ"), String::from("cG"), String::from("re"), String::from("B7"), String::from("2v"), String::from("TL"), String::from("jy"), String::from("wq"), String::from("2Q"), String::from("4C"), String::from("x3"), String::from("un"), String::from("Ub"), String::from("Mb"), String::from("G4"), String::from("7B"), String::from("WX"), String::from("hx"), String::from("Jd"), String::from("IU"), String::from("PZ"), String::from("li"), String::from("8X"), String::from("xf"), String::from("oj"), String::from("gv"), String::from("Bd"), String::from("IY"), String::from("eL"), String::from("Tn"), String::from("mR"), String::from("4c"), String::from("MH"), String::from("Zn"), String::from("wz"), String::from("r5"), String::from("j3"), String::from("w3"), String::from("5F"), String::from("KR"), String::from("hj"), String::from("ri"), String::from("1m"), String::from("gv"), String::from("ye"), String::from("pY"), String::from("GK"), String::from("tx"), String::from("dT"), String::from("rw"), String::from("ap"), String::from("20"), String::from("V9"), String::from("lj"), String::from("95"), String::from("N3"), String::from("TF"), String::from("fM"), String::from("NK"), String::from("jE"), String::from("Ln"), String::from("I5"), String::from("oi"), String::from("lk"), String::from("8d"), String::from("Qc"), String::from("t3")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_269() {
    let k = 1;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "ql.gW.Ye.Bn.Cx.vQ.hK.kL.Wu.3a.v5.nJ.pf.Um.yp.pz.Fs.fV.wh.gE.Zh.nT.Un.T9.IX",
         "ql.gW.Ye.Bn.Cx.vQ.hK.kL.Wu.3a.v5.nJ.pf.Um.yp.pz.Fs.fV.wh.gE.Zh.nT.Un.T9.IX.C3.AY.ok.hi.qF.6P.PL.1H.cb.xo.6K.mx.lS.4e.Fr.lJ.aK.xs.l2.49.UC.RN.mR.eC.6k.uv.TF.76.28.pj.N8.kQ.xe.Ou.ok.nv.3W.9H.h8.BI.nx.Su.yB.LX.z3.DC.kV.WD.AV.sh.tT.SF.8x.YR.gP.cC.F9.zP.n0.YP.Ck.46.Sp.GH.pd.D9.23.sD.yk.8G.2S.dp.Uc.fM.38",
         vec![String::from("C3"), String::from("AY"), String::from("ok"), String::from("hi"), String::from("qF"), String::from("6P"), String::from("PL"), String::from("1H"), String::from("cb"), String::from("xo"), String::from("6K"), String::from("mx"), String::from("lS"), String::from("4e"), String::from("Fr"), String::from("lJ"), String::from("aK"), String::from("xs"), String::from("l2"), String::from("49"), String::from("UC"), String::from("RN"), String::from("mR"), String::from("eC"), String::from("6k"), String::from("uv"), String::from("TF"), String::from("76"), String::from("28"), String::from("pj"), String::from("N8"), String::from("kQ"), String::from("xe"), String::from("Ou"), String::from("ok"), String::from("nv"), String::from("3W"), String::from("9H"), String::from("h8"), String::from("BI"), String::from("nx"), String::from("Su"), String::from("yB"), String::from("LX"), String::from("z3"), String::from("DC"), String::from("kV"), String::from("WD"), String::from("AV"), String::from("sh"), String::from("tT"), String::from("SF"), String::from("8x"), String::from("YR"), String::from("gP"), String::from("cC"), String::from("F9"), String::from("zP"), String::from("n0"), String::from("YP"), String::from("Ck"), String::from("46"), String::from("Sp"), String::from("GH"), String::from("pd"), String::from("D9"), String::from("23"), String::from("sD"), String::from("yk"), String::from("8G"), String::from("2S"), String::from("dp"), String::from("Uc"), String::from("fM"), String::from("38")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_270() {
    let k = 1;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "dU.4A.Ky.w2.y7.oM.mE.MW.Ld.mJ.1u.kL.1I.71.uu.SO.uu.6f.Bu.OD.Lu.GR.za.DV.Pi.OP.KG.MM.qx.PK.9b.FB.8W.0e.fo.f7.Au.oE.eo.F9.n2.Pw.n3.zT.bw.ge.ij.gK.VZ.cn",
         "dU.4A.Ky.w2.y7.oM.mE.MW.Ld.mJ.1u.kL.1I.71.uu.SO.uu.6f.Bu.OD.Lu.GR.za.DV.Pi.OP.KG.MM.qx.PK.9b.FB.8W.0e.fo.f7.Au.oE.eo.F9.n2.Pw.n3.zT.bw.ge.ij.gK.VZ.cn.Ti.Y5.aU.sD.qF.I6.4n.BA.UU.iF.UZ.9r.K0.FA.op.sJ.3A.jG.sK.zf.ov.xo.ee.Er.TV.p4.RS.ci.Dw.Wr.z3.xe.OV.N4.DB.sq.v5.7w.hA.Ei.I3.T3.L8.UJ.IE.53.iI.H1.7y.qW",
         vec![String::from("Ti"), String::from("Y5"), String::from("aU"), String::from("sD"), String::from("qF"), String::from("I6"), String::from("4n"), String::from("BA"), String::from("UU"), String::from("iF"), String::from("UZ"), String::from("9r"), String::from("K0"), String::from("FA"), String::from("op"), String::from("sJ"), String::from("3A"), String::from("jG"), String::from("sK"), String::from("zf"), String::from("ov"), String::from("xo"), String::from("ee"), String::from("Er"), String::from("TV"), String::from("p4"), String::from("RS"), String::from("ci"), String::from("Dw"), String::from("Wr"), String::from("z3"), String::from("xe"), String::from("OV"), String::from("N4"), String::from("DB"), String::from("sq"), String::from("v5"), String::from("7w"), String::from("hA"), String::from("Ei"), String::from("I3"), String::from("T3"), String::from("L8"), String::from("UJ"), String::from("IE"), String::from("53"), String::from("iI"), String::from("H1"), String::from("7y"), String::from("qW")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_271() {
    let k = 1;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "OS.d6.yo.9h.Mi.5L.Sm.H0.Y6.Re.f2.YK.bV.fG.Gi.KX.PP.Rr.qz.l6.mv.jC.Jt.FH.38.LU.G4.P1.8r.cL.zj.Ug.oT.DN.sx.HO.GE.KX.8C.Qi.yo.H2.o6.9n.hQ.bJ.Vi.yf.fD.in.LS.0N.2X.HY.0L.Vl.O2.I1.Jg.uj.hx.1m.Xa.8W.nG.fL.Zi.0b.5F.8q.Io.Qp.c9.AQ.zR",
         "OS.d6.yo.9h.Mi.5L.Sm.H0.Y6.Re.f2.YK.bV.fG.Gi.KX.PP.Rr.qz.l6.mv.jC.Jt.FH.38.LU.G4.P1.8r.cL.zj.Ug.oT.DN.sx.HO.GE.KX.8C.Qi.yo.H2.o6.9n.hQ.bJ.Vi.yf.fD.in.LS.0N.2X.HY.0L.Vl.O2.I1.Jg.uj.hx.1m.Xa.8W.nG.fL.Zi.0b.5F.8q.Io.Qp.c9.AQ.zR.KN.Xk.tc.de.Nt.MN.gE.D6.uF.Tk.1f.vY.AA.cy.JJ.FQ.Wn.VU.wu.dW.i1.9V.PW.2z.Mm",
         vec![String::from("KN"), String::from("Xk"), String::from("tc"), String::from("de"), String::from("Nt"), String::from("MN"), String::from("gE"), String::from("D6"), String::from("uF"), String::from("Tk"), String::from("1f"), String::from("vY"), String::from("AA"), String::from("cy"), String::from("JJ"), String::from("FQ"), String::from("Wn"), String::from("VU"), String::from("wu"), String::from("dW"), String::from("i1"), String::from("9V"), String::from("PW"), String::from("2z"), String::from("Mm")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_272() {
    let k = 1;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Aj.sc.8N.eV.W5.bv.9D.iP.cm.JF.gw.ou.TX.gL.CM.6S.tZ.rX.ra.83.AI.Jb.7U.Ub.PZ.kz.Ts.oi.98.KE.v8.yo.AJ.bd.b4.sD.Pc.7w.uD.FA.Tn.YG.9K.ik.6C.t4.oG.Ii.Ks.45.hC.eM.bk.aJ.ts.zo.Ut.X5.Wt.mz.zM.kw.fz.02.eu.pK.Jb.hp.Cj.kj.B6.LO.BS.jI.4j.wx.j0.s7.UD.Qc.ze.b5.Cx.4T.0j.uw.cK.A6.9h.B3.1a.0l.Ky.jb.PH.ie.iN.nj",
         "Aj.sc.8N.eV.W5.bv.9D.iP.cm.JF.gw.ou.TX.gL.CM.6S.tZ.rX.ra.83.AI.Jb.7U.Ub.PZ.kz.Ts.oi.98.KE.v8.yo.AJ.bd.b4.sD.Pc.7w.uD.FA.Tn.YG.9K.ik.6C.t4.oG.Ii.Ks.45.hC.eM.bk.aJ.ts.zo.Ut.X5.Wt.mz.zM.kw.fz.02.eu.pK.Jb.hp.Cj.kj.B6.LO.BS.jI.4j.wx.j0.s7.UD.Qc.ze.b5.Cx.4T.0j.uw.cK.A6.9h.B3.1a.0l.Ky.jb.PH.ie.iN.nj.ES.Pp",
         vec![String::from("ES"), String::from("Pp")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_273() {
    let k = 1;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "QE.1O.qc.1c.o9.5W.di.p2.xE.CD.7k.9V.gh.4M.xt.g0.yM.GE.Po.7T.lK.0F.Ci.kM.YC.oN.o0.Vw.c7.bB.cS.3D.IT.MI.lP.HG.2H.8u.LK.1O.QC.aX.Pb.eB.wb.ee.W1.bd.0F.DW.xb.bX.m4.7B.T2.EG.yH.8B.qf.We.1W.Zi.yo.2a.PZ.5T.gz.ui.ZO.w8.cQ.sH.6u.Nl.AK.lS.k0.0y.Ut.Yj.yT.lB.Tt.l7.fq.sp.p3.kY.HF.N5.ft.GR.6k.Mw.nt.ic.fS.G6.DM",
         "QE.1O.qc.1c.o9.5W.di.p2.xE.CD.7k.9V.gh.4M.xt.g0.yM.GE.Po.7T.lK.0F.Ci.kM.YC.oN.o0.Vw.c7.bB.cS.3D.IT.MI.lP.HG.2H.8u.LK.1O.QC.aX.Pb.eB.wb.ee.W1.bd.0F.DW.xb.bX.m4.7B.T2.EG.yH.8B.qf.We.1W.Zi.yo.2a.PZ.5T.gz.ui.ZO.w8.cQ.sH.6u.Nl.AK.lS.k0.0y.Ut.Yj.yT.lB.Tt.l7.fq.sp.p3.kY.HF.N5.ft.GR.6k.Mw.nt.ic.fS.G6.DM.ES",
         vec![String::from("ES")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_274() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "kb",
         "kb.We",
         vec![String::from("We")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_275() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "ge",
         "ge.fH.YV.6z.8T",
         vec![String::from("fH"), String::from("YV"), String::from("6z"), String::from("8T")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_276() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "pJ.k1",
         "pJ.k1.Bi.Rt.4T",
         vec![String::from("Bi"), String::from("Rt"), String::from("4T")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_277() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "0N.8H.Te",
         "0N.8H.Te.xL.d0",
         vec![String::from("xL"), String::from("d0")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_278() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "xy.nD.mt.kc",
         "xy.nD.mt.kc.bM",
         vec![String::from("bM")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_279() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "H0",
         "H0.S9.VB.z6.UD.e3.Ob.RB.fS.Rk",
         vec![String::from("S9"), String::from("VB"), String::from("z6"), String::from("UD"), String::from("e3"), String::from("Ob"), String::from("RB"), String::from("fS"), String::from("Rk")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_280() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "vo.VL",
         "vo.VL.VF.uy.Kg.Pa.EZ.yr.Yx.Ri",
         vec![String::from("VF"), String::from("uy"), String::from("Kg"), String::from("Pa"), String::from("EZ"), String::from("yr"), String::from("Yx"), String::from("Ri")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_281() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Hz.TX.I8.Y5.bq",
         "Hz.TX.I8.Y5.bq.R2.o3.28.CO.5A",
         vec![String::from("R2"), String::from("o3"), String::from("28"), String::from("CO"), String::from("5A")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_282() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "tV.bT.6w.1T.AP.no.ae",
         "tV.bT.6w.1T.AP.no.ae.qy.ii.DU",
         vec![String::from("qy"), String::from("ii"), String::from("DU")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_283() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "ne.Yp.IY.gy.VW.s6.c9.dR",
         "ne.Yp.IY.gy.VW.s6.c9.dR.VW.q0",
         vec![String::from("VW"), String::from("q0")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_284() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "YJ.Ab.UE.5k.zm.pD.Ci.t3.rd",
         "YJ.Ab.UE.5k.zm.pD.Ci.t3.rd.QH",
         vec![String::from("QH")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_285() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "5k",
         "5k.fp.ce.rw.vr.Ok.Se.VS.ZP.72.jH.zH.0T.7O.cG.sk.4v.ib.pc.UQ.A4.es.Kg.WE.Ls.WC.s3.2A.Af.PK.Sj.r4.EK.np.k5.Hp.m3.kw.23.Hz.u9.5P.o3.9f.ni.MG.fR.PJ.5m.mv",
         vec![String::from("fp"), String::from("ce"), String::from("rw"), String::from("vr"), String::from("Ok"), String::from("Se"), String::from("VS"), String::from("ZP"), String::from("72"), String::from("jH"), String::from("zH"), String::from("0T"), String::from("7O"), String::from("cG"), String::from("sk"), String::from("4v"), String::from("ib"), String::from("pc"), String::from("UQ"), String::from("A4"), String::from("es"), String::from("Kg"), String::from("WE"), String::from("Ls"), String::from("WC"), String::from("s3"), String::from("2A"), String::from("Af"), String::from("PK"), String::from("Sj"), String::from("r4"), String::from("EK"), String::from("np"), String::from("k5"), String::from("Hp"), String::from("m3"), String::from("kw"), String::from("23"), String::from("Hz"), String::from("u9"), String::from("5P"), String::from("o3"), String::from("9f"), String::from("ni"), String::from("MG"), String::from("fR"), String::from("PJ"), String::from("5m"), String::from("mv")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_286() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "FB.hp",
         "FB.hp.nj.bU.EN.7F.jg.62.vB.b4.zU.6s.M1.BQ.pq.VV.8f.wb.rN.Iz.cQ.Rc.Sl.YI.UR.9V.wF.lF.HF.8H.MV.IN.ll.Ci.ni.9Y.MK.zP.gh.HC.rR.Fy.0e.vq.DQ.B0.Ds.Ik.RQ.pG",
         vec![String::from("nj"), String::from("bU"), String::from("EN"), String::from("7F"), String::from("jg"), String::from("62"), String::from("vB"), String::from("b4"), String::from("zU"), String::from("6s"), String::from("M1"), String::from("BQ"), String::from("pq"), String::from("VV"), String::from("8f"), String::from("wb"), String::from("rN"), String::from("Iz"), String::from("cQ"), String::from("Rc"), String::from("Sl"), String::from("YI"), String::from("UR"), String::from("9V"), String::from("wF"), String::from("lF"), String::from("HF"), String::from("8H"), String::from("MV"), String::from("IN"), String::from("ll"), String::from("Ci"), String::from("ni"), String::from("9Y"), String::from("MK"), String::from("zP"), String::from("gh"), String::from("HC"), String::from("rR"), String::from("Fy"), String::from("0e"), String::from("vq"), String::from("DQ"), String::from("B0"), String::from("Ds"), String::from("Ik"), String::from("RQ"), String::from("pG")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_287() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "sS.MW.jE.La.Y1.bY.6O.be.uN.IR.Yl.0J",
         "sS.MW.jE.La.Y1.bY.6O.be.uN.IR.Yl.0J.pV.3u.T0.2Y.Ht.ZH.K7.7o.f6.IG.Zp.5b.4k.Dz.lV.QB.Pa.AO.91.tj.lk.W2.sU.he.Zh.oZ.zs.aL.Qk.YQ.Ex.gF.mE.UH.aD.qS.Jf.Xz",
         vec![String::from("pV"), String::from("3u"), String::from("T0"), String::from("2Y"), String::from("Ht"), String::from("ZH"), String::from("K7"), String::from("7o"), String::from("f6"), String::from("IG"), String::from("Zp"), String::from("5b"), String::from("4k"), String::from("Dz"), String::from("lV"), String::from("QB"), String::from("Pa"), String::from("AO"), String::from("91"), String::from("tj"), String::from("lk"), String::from("W2"), String::from("sU"), String::from("he"), String::from("Zh"), String::from("oZ"), String::from("zs"), String::from("aL"), String::from("Qk"), String::from("YQ"), String::from("Ex"), String::from("gF"), String::from("mE"), String::from("UH"), String::from("aD"), String::from("qS"), String::from("Jf"), String::from("Xz")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_288() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "47.My.nQ.rz.S2.Vq.mu.Dw.RG.qG.tE.D7.2M.FM.jq.t0.Td.lH.Rw.D9.M6.fI.MY.ys.N2",
         "47.My.nQ.rz.S2.Vq.mu.Dw.RG.qG.tE.D7.2M.FM.jq.t0.Td.lH.Rw.D9.M6.fI.MY.ys.N2.hl.1A.dV.ln.on.T5.4g.Le.19.wr.JR.Ri.R0.KI.0n.uX.DW.Lg.dd.OU.4K.y9.Se.Ly.bm",
         vec![String::from("hl"), String::from("1A"), String::from("dV"), String::from("ln"), String::from("on"), String::from("T5"), String::from("4g"), String::from("Le"), String::from("19"), String::from("wr"), String::from("JR"), String::from("Ri"), String::from("R0"), String::from("KI"), String::from("0n"), String::from("uX"), String::from("DW"), String::from("Lg"), String::from("dd"), String::from("OU"), String::from("4K"), String::from("y9"), String::from("Se"), String::from("Ly"), String::from("bm")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_289() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "7S.EV.EX.vX.P6.ul.yN.si.xD.5N.G2.3r.XG.lG.C8.1c.d0.e7.c6.gJ.ay.LQ.7Q.Sl.7w.jc.8D.wc.7O.Ax.aN.7F.z3.TI.dg.iT.nM",
         "7S.EV.EX.vX.P6.ul.yN.si.xD.5N.G2.3r.XG.lG.C8.1c.d0.e7.c6.gJ.ay.LQ.7Q.Sl.7w.jc.8D.wc.7O.Ax.aN.7F.z3.TI.dg.iT.nM.zi.m1.Wm.Vv.XP.kP.rb.6Z.k3.4i.74.VW.lY",
         vec![String::from("zi"), String::from("m1"), String::from("Wm"), String::from("Vv"), String::from("XP"), String::from("kP"), String::from("rb"), String::from("6Z"), String::from("k3"), String::from("4i"), String::from("74"), String::from("VW"), String::from("lY")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_290() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "MJ.6X.lV.io.Lo.jv.Fd.YZ.6s.ow.qf.US.eq.Lb.Ej.5X.5x.Cm.i9.97.Vz.fZ.p2.EP.Ne.Lt.DL.qS.uc.77.oB.tn.eJ.SM.gR.yM.Gn.BY.a4.XJ.zO.xZ.8a.Bk.jy.es.0q.BS",
         "MJ.6X.lV.io.Lo.jv.Fd.YZ.6s.ow.qf.US.eq.Lb.Ej.5X.5x.Cm.i9.97.Vz.fZ.p2.EP.Ne.Lt.DL.qS.uc.77.oB.tn.eJ.SM.gR.yM.Gn.BY.a4.XJ.zO.xZ.8a.Bk.jy.es.0q.BS.Iz.CP",
         vec![String::from("Iz"), String::from("CP")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_291() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "wl.GY.HU.Tv.GW.wa.3m.st.mF.Ct.Oi.uK.Rh.Io.oH.g7.GT.dk.qC.Ip.qy.5K.Fc.Ps.Zm.5p.QN.fJ.Pu.98.cq.7e.2I.vG.TV.gB.n6.TX.87.xW.bS.j5.SO.RB.1Z.Lb.QY.LO.hH",
         "wl.GY.HU.Tv.GW.wa.3m.st.mF.Ct.Oi.uK.Rh.Io.oH.g7.GT.dk.qC.Ip.qy.5K.Fc.Ps.Zm.5p.QN.fJ.Pu.98.cq.7e.2I.vG.TV.gB.n6.TX.87.xW.bS.j5.SO.RB.1Z.Lb.QY.LO.hH.PK",
         vec![String::from("PK")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_292() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "37",
         "37.aD.BD.Cn.DA.Jn.8O.D8.2i.J2.Gl.Jt.2q.TI.5M.xj.TL.iu.wg.CG.O9.QD.A3.n4.c3.ak.7x.S2.C8.5d.WR.5e.zi.IL.QQ.SS.5h.gn.tw.wV.In.T6.OR.TA.Mx.0O.32.xc.HV.Ub.qb.hX.sO.mb.nH.aP.vB.Yq.d5.QQ.4p.xg.Z7.xA.gA.0O.5X.gd.M3.K6.1k.wO.Ts.Nf.Qy.G7.DV.gt.Q0.zw.Ff.Ty.m4.q5.Bg.EY.Ow.ET.MN.Ai.4j.0H.ME.QP.Xx.QL.J9.si.rO.tW",
         vec![String::from("aD"), String::from("BD"), String::from("Cn"), String::from("DA"), String::from("Jn"), String::from("8O"), String::from("D8"), String::from("2i"), String::from("J2"), String::from("Gl"), String::from("Jt"), String::from("2q"), String::from("TI"), String::from("5M"), String::from("xj"), String::from("TL"), String::from("iu"), String::from("wg"), String::from("CG"), String::from("O9"), String::from("QD"), String::from("A3"), String::from("n4"), String::from("c3"), String::from("ak"), String::from("7x"), String::from("S2"), String::from("C8"), String::from("5d"), String::from("WR"), String::from("5e"), String::from("zi"), String::from("IL"), String::from("QQ"), String::from("SS"), String::from("5h"), String::from("gn"), String::from("tw"), String::from("wV"), String::from("In"), String::from("T6"), String::from("OR"), String::from("TA"), String::from("Mx"), String::from("0O"), String::from("32"), String::from("xc"), String::from("HV"), String::from("Ub"), String::from("qb"), String::from("hX"), String::from("sO"), String::from("mb"), String::from("nH"), String::from("aP"), String::from("vB"), String::from("Yq"), String::from("d5"), String::from("QQ"), String::from("4p"), String::from("xg"), String::from("Z7"), String::from("xA"), String::from("gA"), String::from("0O"), String::from("5X"), String::from("gd"), String::from("M3"), String::from("K6"), String::from("1k"), String::from("wO"), String::from("Ts"), String::from("Nf"), String::from("Qy"), String::from("G7"), String::from("DV"), String::from("gt"), String::from("Q0"), String::from("zw"), String::from("Ff"), String::from("Ty"), String::from("m4"), String::from("q5"), String::from("Bg"), String::from("EY"), String::from("Ow"), String::from("ET"), String::from("MN"), String::from("Ai"), String::from("4j"), String::from("0H"), String::from("ME"), String::from("QP"), String::from("Xx"), String::from("QL"), String::from("J9"), String::from("si"), String::from("rO"), String::from("tW")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_293() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "It.Fr",
         "It.Fr.xK.7a.yJ.XT.Pz.gs.tL.0o.5T.bO.3h.Ph.uY.3l.JD.pZ.hu.4N.fv.Ag.8V.x1.vq.yC.7D.aD.FN.rj.yR.Vp.Tu.fD.MA.cl.3b.nb.Kb.rQ.xY.9e.Cx.iQ.hc.PU.cd.t9.j2.Gu.fS.ON.k9.07.dG.Ib.5r.3g.F9.v3.tR.lS.JC.0n.it.UJ.FG.dE.bK.UB.Cz.9M.In.EZ.Lw.p7.Rg.EM.Hw.du.Dt.cc.B4.nN.9T.tc.hW.mb.7F.rK.jM.14.w4.MT.de.p4.MM.C8.Cz.AO",
         vec![String::from("xK"), String::from("7a"), String::from("yJ"), String::from("XT"), String::from("Pz"), String::from("gs"), String::from("tL"), String::from("0o"), String::from("5T"), String::from("bO"), String::from("3h"), String::from("Ph"), String::from("uY"), String::from("3l"), String::from("JD"), String::from("pZ"), String::from("hu"), String::from("4N"), String::from("fv"), String::from("Ag"), String::from("8V"), String::from("x1"), String::from("vq"), String::from("yC"), String::from("7D"), String::from("aD"), String::from("FN"), String::from("rj"), String::from("yR"), String::from("Vp"), String::from("Tu"), String::from("fD"), String::from("MA"), String::from("cl"), String::from("3b"), String::from("nb"), String::from("Kb"), String::from("rQ"), String::from("xY"), String::from("9e"), String::from("Cx"), String::from("iQ"), String::from("hc"), String::from("PU"), String::from("cd"), String::from("t9"), String::from("j2"), String::from("Gu"), String::from("fS"), String::from("ON"), String::from("k9"), String::from("07"), String::from("dG"), String::from("Ib"), String::from("5r"), String::from("3g"), String::from("F9"), String::from("v3"), String::from("tR"), String::from("lS"), String::from("JC"), String::from("0n"), String::from("it"), String::from("UJ"), String::from("FG"), String::from("dE"), String::from("bK"), String::from("UB"), String::from("Cz"), String::from("9M"), String::from("In"), String::from("EZ"), String::from("Lw"), String::from("p7"), String::from("Rg"), String::from("EM"), String::from("Hw"), String::from("du"), String::from("Dt"), String::from("cc"), String::from("B4"), String::from("nN"), String::from("9T"), String::from("tc"), String::from("hW"), String::from("mb"), String::from("7F"), String::from("rK"), String::from("jM"), String::from("14"), String::from("w4"), String::from("MT"), String::from("de"), String::from("p4"), String::from("MM"), String::from("C8"), String::from("Cz"), String::from("AO")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_294() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "z4.Vf.l0.ra.tH.6j.G3.0g.bA.jj.Gh.h9.ag.0z.kd.iB.BM.Hh.o7.ja.1j.AV.YA.W4.1p",
         "z4.Vf.l0.ra.tH.6j.G3.0g.bA.jj.Gh.h9.ag.0z.kd.iB.BM.Hh.o7.ja.1j.AV.YA.W4.1p.Cc.hS.Qa.dn.Lu.R3.MM.hE.7s.Gy.Qf.lJ.nz.jB.RS.uW.2W.s4.vf.FC.xw.Rz.yv.OY.5z.NT.p4.We.7N.rp.Y2.Ar.Xc.Ro.n9.5z.pP.uw.dN.J2.3f.js.pJ.UQ.JP.MK.P6.Cd.Xi.ml.Ia.Ph.BI.O9.v1.31.O6.R8.32.va.MM.Wz.2C.eI.PZ.an.H5.Dp.qo.g5.if.2G.dE.qT.0V",
         vec![String::from("Cc"), String::from("hS"), String::from("Qa"), String::from("dn"), String::from("Lu"), String::from("R3"), String::from("MM"), String::from("hE"), String::from("7s"), String::from("Gy"), String::from("Qf"), String::from("lJ"), String::from("nz"), String::from("jB"), String::from("RS"), String::from("uW"), String::from("2W"), String::from("s4"), String::from("vf"), String::from("FC"), String::from("xw"), String::from("Rz"), String::from("yv"), String::from("OY"), String::from("5z"), String::from("NT"), String::from("p4"), String::from("We"), String::from("7N"), String::from("rp"), String::from("Y2"), String::from("Ar"), String::from("Xc"), String::from("Ro"), String::from("n9"), String::from("5z"), String::from("pP"), String::from("uw"), String::from("dN"), String::from("J2"), String::from("3f"), String::from("js"), String::from("pJ"), String::from("UQ"), String::from("JP"), String::from("MK"), String::from("P6"), String::from("Cd"), String::from("Xi"), String::from("ml"), String::from("Ia"), String::from("Ph"), String::from("BI"), String::from("O9"), String::from("v1"), String::from("31"), String::from("O6"), String::from("R8"), String::from("32"), String::from("va"), String::from("MM"), String::from("Wz"), String::from("2C"), String::from("eI"), String::from("PZ"), String::from("an"), String::from("H5"), String::from("Dp"), String::from("qo"), String::from("g5"), String::from("if"), String::from("2G"), String::from("dE"), String::from("qT"), String::from("0V")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_295() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "xe.Ob.Nv.vB.DL.Pf.Ay.3W.f5.m9.px.Zn.Yi.Q4.nx.pj.7m.xY.sd.Ga.8O.CS.Ej.0Z.11.9u.uT.yW.ro.t5.NJ.Rr.NU.tC.pH.hP.RZ.Q1.84.SP.ns.Oc.Fw.OB.PH.m3.FK.fZ.OA.rZ",
         "xe.Ob.Nv.vB.DL.Pf.Ay.3W.f5.m9.px.Zn.Yi.Q4.nx.pj.7m.xY.sd.Ga.8O.CS.Ej.0Z.11.9u.uT.yW.ro.t5.NJ.Rr.NU.tC.pH.hP.RZ.Q1.84.SP.ns.Oc.Fw.OB.PH.m3.FK.fZ.OA.rZ.Wc.7F.UI.yO.1Z.Ya.7p.Tq.5m.HU.ug.Sn.lp.Gq.Zq.wO.IQ.Eo.f6.xy.Uz.vm.Og.jo.Ic.mf.OS.gn.sg.0E.PS.Gw.O4.KD.pD.1Y.KQ.i2.7N.Qk.ul.73.u9.Vq.Y5.mI.5r.GD.jU.wC",
         vec![String::from("Wc"), String::from("7F"), String::from("UI"), String::from("yO"), String::from("1Z"), String::from("Ya"), String::from("7p"), String::from("Tq"), String::from("5m"), String::from("HU"), String::from("ug"), String::from("Sn"), String::from("lp"), String::from("Gq"), String::from("Zq"), String::from("wO"), String::from("IQ"), String::from("Eo"), String::from("f6"), String::from("xy"), String::from("Uz"), String::from("vm"), String::from("Og"), String::from("jo"), String::from("Ic"), String::from("mf"), String::from("OS"), String::from("gn"), String::from("sg"), String::from("0E"), String::from("PS"), String::from("Gw"), String::from("O4"), String::from("KD"), String::from("pD"), String::from("1Y"), String::from("KQ"), String::from("i2"), String::from("7N"), String::from("Qk"), String::from("ul"), String::from("73"), String::from("u9"), String::from("Vq"), String::from("Y5"), String::from("mI"), String::from("5r"), String::from("GD"), String::from("jU"), String::from("wC")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_296() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "v5.n2.ab.4i.t3.xq.I4.SP.ij.re.W0.w0.EV.9d.QU.3j.O0.rU.T5.2u.bi.kF.85.6K.Dr.0H.KH.4n.Ea.3T.vp.mh.uG.xh.uR.Zh.44.p6.bJ.KK.ck.0i.CQ.i6.BY.pr.hS.c6.R1.0K.KE.LY.Q7.cp.Ou.lL.A2.uB.Mn.Ak.2C.Rm.vO.Fi.sy.DH.PH.3r.SS.JX.q9.WP.Ez.SO.qS",
         "v5.n2.ab.4i.t3.xq.I4.SP.ij.re.W0.w0.EV.9d.QU.3j.O0.rU.T5.2u.bi.kF.85.6K.Dr.0H.KH.4n.Ea.3T.vp.mh.uG.xh.uR.Zh.44.p6.bJ.KK.ck.0i.CQ.i6.BY.pr.hS.c6.R1.0K.KE.LY.Q7.cp.Ou.lL.A2.uB.Mn.Ak.2C.Rm.vO.Fi.sy.DH.PH.3r.SS.JX.q9.WP.Ez.SO.qS.qY.3F.ID.LS.eK.0u.da.Ax.UB.ff.v6.SJ.57.6h.w9.BA.ZI.23.Wm.VC.FF.vI.fD.Ld.sa",
         vec![String::from("qY"), String::from("3F"), String::from("ID"), String::from("LS"), String::from("eK"), String::from("0u"), String::from("da"), String::from("Ax"), String::from("UB"), String::from("ff"), String::from("v6"), String::from("SJ"), String::from("57"), String::from("6h"), String::from("w9"), String::from("BA"), String::from("ZI"), String::from("23"), String::from("Wm"), String::from("VC"), String::from("FF"), String::from("vI"), String::from("fD"), String::from("Ld"), String::from("sa")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_297() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "YI.mE.Lo.et.WE.y9.Q9.qg.kP.Ot.bt.vm.aj.Te.SF.6b.Tx.Bq.kU.3p.w7.cf.xa.al.az.Wd.f2.2b.DE.CT.Xh.F3.F5.ZY.0d.Oe.9C.5U.rL.TF.5g.ut.aX.IP.SZ.8r.qw.ry.p5.k4.Xq.LU.Va.2W.dd.Be.HQ.Vs.ZO.Xf.hK.Ak.2I.hE.U7.05.Wv.wF.fx.sP.Lx.SM.ll.fE.Rz.qE.HY.UU.ZZ.RT.uf.Xj.Nd.Mw.9p.eg.2V.nw.tx.sN.5L.Xf.QR.Zf.Y5.6C.Tj.Zh",
         "YI.mE.Lo.et.WE.y9.Q9.qg.kP.Ot.bt.vm.aj.Te.SF.6b.Tx.Bq.kU.3p.w7.cf.xa.al.az.Wd.f2.2b.DE.CT.Xh.F3.F5.ZY.0d.Oe.9C.5U.rL.TF.5g.ut.aX.IP.SZ.8r.qw.ry.p5.k4.Xq.LU.Va.2W.dd.Be.HQ.Vs.ZO.Xf.hK.Ak.2I.hE.U7.05.Wv.wF.fx.sP.Lx.SM.ll.fE.Rz.qE.HY.UU.ZZ.RT.uf.Xj.Nd.Mw.9p.eg.2V.nw.tx.sN.5L.Xf.QR.Zf.Y5.6C.Tj.Zh.bX.tX",
         vec![String::from("bX"), String::from("tX")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_298() {
    let k = 1;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "03.xP.F4.cK.Gc.0F.tz.ek.uF.qr.f5.UF.rT.0R.A8.qo.zL.05.li.1X.Lu.e4.ww.9k.jd.v7.of.5c.Rd.Cb.jy.lI.6M.a5.6O.R2.C9.KK.eh.nr.p3.LT.QP.P9.RN.mm.jH.Fu.9i.Rj.3h.0M.8u.Bp.9S.ak.Zk.I9.MQ.iS.qc.qz.hl.Vx.H6.HS.3d.sL.EE.nZ.pN.X0.bo.Ga.km.qL.IP.zW.5E.R2.np.w7.JE.6k.VQ.97.qM.BS.Xj.9t.1X.6F.o3.qP.9C.VR.06.9C.YT",
         "03.xP.F4.cK.Gc.0F.tz.ek.uF.qr.f5.UF.rT.0R.A8.qo.zL.05.li.1X.Lu.e4.ww.9k.jd.v7.of.5c.Rd.Cb.jy.lI.6M.a5.6O.R2.C9.KK.eh.nr.p3.LT.QP.P9.RN.mm.jH.Fu.9i.Rj.3h.0M.8u.Bp.9S.ak.Zk.I9.MQ.iS.qc.qz.hl.Vx.H6.HS.3d.sL.EE.nZ.pN.X0.bo.Ga.km.qL.IP.zW.5E.R2.np.w7.JE.6k.VQ.97.qM.BS.Xj.9t.1X.6F.o3.qP.9C.VR.06.9C.YT.Ed",
         vec![String::from("Ed")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_299() {
    let k = 1;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "gI",
         "gI.4i",
         vec![String::from("4i")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_300() {
    let k = 1;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "E7",
         "E7.wF.3R.La.OE",
         vec![String::from("wF"), String::from("3R"), String::from("La"), String::from("OE")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_301() {
    let k = 1;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Tm.sx",
         "Tm.sx.3n.Zn.6h",
         vec![String::from("3n"), String::from("Zn"), String::from("6h")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_302() {
    let k = 1;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Tk.Du.Y9",
         "Tk.Du.Y9.7s.9N",
         vec![String::from("7s"), String::from("9N")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_303() {
    let k = 1;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Iu.Eb.PE.R5",
         "Iu.Eb.PE.R5.gO",
         vec![String::from("gO")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_304() {
    let k = 1;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Jl",
         "Jl.uq.f3.MJ.Ba.wB.QX.BT.0r.zO",
         vec![String::from("uq"), String::from("f3"), String::from("MJ"), String::from("Ba"), String::from("wB"), String::from("QX"), String::from("BT"), String::from("0r"), String::from("zO")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_305() {
    let k = 1;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "BT.HH",
         "BT.HH.HG.sg.LK.1X.Zg.sT.Qc.K9",
         vec![String::from("HG"), String::from("sg"), String::from("LK"), String::from("1X"), String::from("Zg"), String::from("sT"), String::from("Qc"), String::from("K9")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_306() {
    let k = 1;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "B7.98.CA.iV.6j",
         "B7.98.CA.iV.6j.Hg.WU.3H.ZC.Qv",
         vec![String::from("Hg"), String::from("WU"), String::from("3H"), String::from("ZC"), String::from("Qv")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_307() {
    let k = 1;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "b7.Yh.XY.dE.Pd.03.pC",
         "b7.Yh.XY.dE.Pd.03.pC.FK.l0.9u",
         vec![String::from("FK"), String::from("l0"), String::from("9u")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_308() {
    let k = 1;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "wt.x4.ej.fv.an.1A.VE.ba",
         "wt.x4.ej.fv.an.1A.VE.ba.Dz.X8",
         vec![String::from("Dz"), String::from("X8")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_309() {
    let k = 1;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "j0.W3.g7.YF.OY.E9.SW.jR.IQ",
         "j0.W3.g7.YF.OY.E9.SW.jR.IQ.2T",
         vec![String::from("2T")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_310() {
    let k = 1;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "H9",
         "H9.ky.9o.PS.KQ.OI.r0.6w.ta.iV.WV.G2.xU.BZ.4b.l0.Kf.IM.PL.zv.D8.Uj.76.Ao.Nh.lu.aX.F8.d6.0A.iU.HB.jl.QR.J2.0b.O0.06.S4.ZU.4G.az.u7.lY.SX.5o.TY.UB.yJ.oR",
         vec![String::from("ky"), String::from("9o"), String::from("PS"), String::from("KQ"), String::from("OI"), String::from("r0"), String::from("6w"), String::from("ta"), String::from("iV"), String::from("WV"), String::from("G2"), String::from("xU"), String::from("BZ"), String::from("4b"), String::from("l0"), String::from("Kf"), String::from("IM"), String::from("PL"), String::from("zv"), String::from("D8"), String::from("Uj"), String::from("76"), String::from("Ao"), String::from("Nh"), String::from("lu"), String::from("aX"), String::from("F8"), String::from("d6"), String::from("0A"), String::from("iU"), String::from("HB"), String::from("jl"), String::from("QR"), String::from("J2"), String::from("0b"), String::from("O0"), String::from("06"), String::from("S4"), String::from("ZU"), String::from("4G"), String::from("az"), String::from("u7"), String::from("lY"), String::from("SX"), String::from("5o"), String::from("TY"), String::from("UB"), String::from("yJ"), String::from("oR")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_311() {
    let k = 1;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "OR.dl",
         "OR.dl.z7.KA.4A.GQ.km.bG.X0.TJ.lz.ke.qo.Ef.Wl.B3.Gl.Dq.5Q.CK.v2.OU.42.i5.US.o6.jt.3E.Rj.qW.BL.Ph.vA.nJ.G0.5p.mp.d7.gd.Ht.oO.5o.Rj.Jb.aT.Ef.Kw.pp.ni.Eu",
         vec![String::from("z7"), String::from("KA"), String::from("4A"), String::from("GQ"), String::from("km"), String::from("bG"), String::from("X0"), String::from("TJ"), String::from("lz"), String::from("ke"), String::from("qo"), String::from("Ef"), String::from("Wl"), String::from("B3"), String::from("Gl"), String::from("Dq"), String::from("5Q"), String::from("CK"), String::from("v2"), String::from("OU"), String::from("42"), String::from("i5"), String::from("US"), String::from("o6"), String::from("jt"), String::from("3E"), String::from("Rj"), String::from("qW"), String::from("BL"), String::from("Ph"), String::from("vA"), String::from("nJ"), String::from("G0"), String::from("5p"), String::from("mp"), String::from("d7"), String::from("gd"), String::from("Ht"), String::from("oO"), String::from("5o"), String::from("Rj"), String::from("Jb"), String::from("aT"), String::from("Ef"), String::from("Kw"), String::from("pp"), String::from("ni"), String::from("Eu")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_312() {
    let k = 1;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Eu.FK.Gz.V9.bc.4G.1v.cd.S7.sz.Pk.pa",
         "Eu.FK.Gz.V9.bc.4G.1v.cd.S7.sz.Pk.pa.j4.UG.yb.Lw.Sv.Pn.jL.qn.yu.bs.tL.MM.1D.Wm.47.9K.By.EH.Cu.FJ.jX.Xo.nm.b1.oz.T9.IC.Er.54.o8.HL.tj.Sg.xC.zg.lS.cX.of",
         vec![String::from("j4"), String::from("UG"), String::from("yb"), String::from("Lw"), String::from("Sv"), String::from("Pn"), String::from("jL"), String::from("qn"), String::from("yu"), String::from("bs"), String::from("tL"), String::from("MM"), String::from("1D"), String::from("Wm"), String::from("47"), String::from("9K"), String::from("By"), String::from("EH"), String::from("Cu"), String::from("FJ"), String::from("jX"), String::from("Xo"), String::from("nm"), String::from("b1"), String::from("oz"), String::from("T9"), String::from("IC"), String::from("Er"), String::from("54"), String::from("o8"), String::from("HL"), String::from("tj"), String::from("Sg"), String::from("xC"), String::from("zg"), String::from("lS"), String::from("cX"), String::from("of")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_313() {
    let k = 1;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "NH.uk.WE.hF.a2.uO.7N.9N.U0.91.K4.Qd.xo.Hn.kj.XM.RV.IO.s7.SQ.Zp.WT.46.mh.ht",
         "NH.uk.WE.hF.a2.uO.7N.9N.U0.91.K4.Qd.xo.Hn.kj.XM.RV.IO.s7.SQ.Zp.WT.46.mh.ht.NC.kI.pz.4B.GZ.ud.0e.gZ.3K.es.aZ.lq.Ai.ME.N6.Nq.xu.o3.aB.1T.ic.19.6M.n8.6B",
         vec![String::from("NC"), String::from("kI"), String::from("pz"), String::from("4B"), String::from("GZ"), String::from("ud"), String::from("0e"), String::from("gZ"), String::from("3K"), String::from("es"), String::from("aZ"), String::from("lq"), String::from("Ai"), String::from("ME"), String::from("N6"), String::from("Nq"), String::from("xu"), String::from("o3"), String::from("aB"), String::from("1T"), String::from("ic"), String::from("19"), String::from("6M"), String::from("n8"), String::from("6B")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_314() {
    let k = 1;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "mn.Om.45.hm.fc.12.CE.AB.s4.rJ.Zn.be.7T.uP.Up.k9.CY.sQ.vG.4E.QT.x4.ys.wA.xV.2f.ZC.mr.nH.4o.mW.4Q.Tu.jb.c5.Em.iP",
         "mn.Om.45.hm.fc.12.CE.AB.s4.rJ.Zn.be.7T.uP.Up.k9.CY.sQ.vG.4E.QT.x4.ys.wA.xV.2f.ZC.mr.nH.4o.mW.4Q.Tu.jb.c5.Em.iP.mf.Ei.mo.rw.kR.4l.Ag.65.n1.8r.Id.BJ.Wh",
         vec![String::from("mf"), String::from("Ei"), String::from("mo"), String::from("rw"), String::from("kR"), String::from("4l"), String::from("Ag"), String::from("65"), String::from("n1"), String::from("8r"), String::from("Id"), String::from("BJ"), String::from("Wh")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_315() {
    let k = 1;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Tv.3Y.fl.9F.3F.i9.kV.3n.xC.nw.r1.NG.8W.pA.BE.Ch.AE.1K.wm.KE.T4.oh.pm.Bi.Gb.7l.j6.TQ.Ca.yV.66.kA.w1.ym.0Z.ez.JR.VY.NF.dV.ti.a6.E3.kz.82.mS.ZX.37",
         "Tv.3Y.fl.9F.3F.i9.kV.3n.xC.nw.r1.NG.8W.pA.BE.Ch.AE.1K.wm.KE.T4.oh.pm.Bi.Gb.7l.j6.TQ.Ca.yV.66.kA.w1.ym.0Z.ez.JR.VY.NF.dV.ti.a6.E3.kz.82.mS.ZX.37.gH.Es",
         vec![String::from("gH"), String::from("Es")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_316() {
    let k = 1;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "VU.0K.2y.Hw.JN.Xi.RQ.rG.OW.DX.vg.6D.XO.mJ.cH.1q.oL.ZQ.zi.hB.xM.Qp.s3.0P.SW.ss.sD.9j.PN.uz.4S.5k.Ir.Q5.v9.P8.iI.0Y.ni.rp.V2.jR.yS.1Z.63.dg.S6.ca.Cl",
         "VU.0K.2y.Hw.JN.Xi.RQ.rG.OW.DX.vg.6D.XO.mJ.cH.1q.oL.ZQ.zi.hB.xM.Qp.s3.0P.SW.ss.sD.9j.PN.uz.4S.5k.Ir.Q5.v9.P8.iI.0Y.ni.rp.V2.jR.yS.1Z.63.dg.S6.ca.Cl.8m",
         vec![String::from("8m")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_317() {
    let k = 1;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "tR",
         "tR.b9.zV.FG.7I.Mb.V7.KC.XC.ut.ix.0h.DZ.lo.0Z.0t.Lc.MV.CU.3w.xs.yN.2J.1T.WA.l4.qz.QR.tx.TC.TT.AQ.6t.6j.D0.OE.3a.iI.de.V8.Lh.WM.VC.rR.as.SB.j0.7k.gY.DQ.iS.FI.ib.Gk.y1.FA.6S.r8.NF.It.Fh.SB.PB.QV.Nq.l6.HT.MF.l2.5E.oL.P0.Jx.SQ.uR.Xt.WQ.2K.QC.7x.vC.sD.ZV.WV.cW.8a.Ez.fn.82.e3.DZ.fp.vj.kb.ym.JY.lE.6O.ZL.Ma",
         vec![String::from("b9"), String::from("zV"), String::from("FG"), String::from("7I"), String::from("Mb"), String::from("V7"), String::from("KC"), String::from("XC"), String::from("ut"), String::from("ix"), String::from("0h"), String::from("DZ"), String::from("lo"), String::from("0Z"), String::from("0t"), String::from("Lc"), String::from("MV"), String::from("CU"), String::from("3w"), String::from("xs"), String::from("yN"), String::from("2J"), String::from("1T"), String::from("WA"), String::from("l4"), String::from("qz"), String::from("QR"), String::from("tx"), String::from("TC"), String::from("TT"), String::from("AQ"), String::from("6t"), String::from("6j"), String::from("D0"), String::from("OE"), String::from("3a"), String::from("iI"), String::from("de"), String::from("V8"), String::from("Lh"), String::from("WM"), String::from("VC"), String::from("rR"), String::from("as"), String::from("SB"), String::from("j0"), String::from("7k"), String::from("gY"), String::from("DQ"), String::from("iS"), String::from("FI"), String::from("ib"), String::from("Gk"), String::from("y1"), String::from("FA"), String::from("6S"), String::from("r8"), String::from("NF"), String::from("It"), String::from("Fh"), String::from("SB"), String::from("PB"), String::from("QV"), String::from("Nq"), String::from("l6"), String::from("HT"), String::from("MF"), String::from("l2"), String::from("5E"), String::from("oL"), String::from("P0"), String::from("Jx"), String::from("SQ"), String::from("uR"), String::from("Xt"), String::from("WQ"), String::from("2K"), String::from("QC"), String::from("7x"), String::from("vC"), String::from("sD"), String::from("ZV"), String::from("WV"), String::from("cW"), String::from("8a"), String::from("Ez"), String::from("fn"), String::from("82"), String::from("e3"), String::from("DZ"), String::from("fp"), String::from("vj"), String::from("kb"), String::from("ym"), String::from("JY"), String::from("lE"), String::from("6O"), String::from("ZL"), String::from("Ma")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_318() {
    let k = 1;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "KX.sJ",
         "KX.sJ.R7.pn.Lk.fr.Vg.Z3.Gz.qo.LH.u5.jU.jw.lo.uu.Cx.7I.bH.78.AN.55.aN.C4.eF.vD.tC.wq.cz.0N.3i.2R.xJ.zB.ea.dE.Zc.XY.AJ.Hw.gI.ZB.Lv.I0.Ij.po.OL.IU.GW.Z1.L2.hh.Xd.K6.kO.4h.LL.Nx.va.MG.ZI.VH.os.e3.G5.AC.DN.B8.qX.SW.zb.lR.bv.SS.V3.we.Un.hl.Zm.MX.gA.BY.iO.gc.S1.Ot.th.iM.iE.Bh.sL.NU.JE.9e.RA.v9.1m.OO.Nl.9l",
         vec![String::from("R7"), String::from("pn"), String::from("Lk"), String::from("fr"), String::from("Vg"), String::from("Z3"), String::from("Gz"), String::from("qo"), String::from("LH"), String::from("u5"), String::from("jU"), String::from("jw"), String::from("lo"), String::from("uu"), String::from("Cx"), String::from("7I"), String::from("bH"), String::from("78"), String::from("AN"), String::from("55"), String::from("aN"), String::from("C4"), String::from("eF"), String::from("vD"), String::from("tC"), String::from("wq"), String::from("cz"), String::from("0N"), String::from("3i"), String::from("2R"), String::from("xJ"), String::from("zB"), String::from("ea"), String::from("dE"), String::from("Zc"), String::from("XY"), String::from("AJ"), String::from("Hw"), String::from("gI"), String::from("ZB"), String::from("Lv"), String::from("I0"), String::from("Ij"), String::from("po"), String::from("OL"), String::from("IU"), String::from("GW"), String::from("Z1"), String::from("L2"), String::from("hh"), String::from("Xd"), String::from("K6"), String::from("kO"), String::from("4h"), String::from("LL"), String::from("Nx"), String::from("va"), String::from("MG"), String::from("ZI"), String::from("VH"), String::from("os"), String::from("e3"), String::from("G5"), String::from("AC"), String::from("DN"), String::from("B8"), String::from("qX"), String::from("SW"), String::from("zb"), String::from("lR"), String::from("bv"), String::from("SS"), String::from("V3"), String::from("we"), String::from("Un"), String::from("hl"), String::from("Zm"), String::from("MX"), String::from("gA"), String::from("BY"), String::from("iO"), String::from("gc"), String::from("S1"), String::from("Ot"), String::from("th"), String::from("iM"), String::from("iE"), String::from("Bh"), String::from("sL"), String::from("NU"), String::from("JE"), String::from("9e"), String::from("RA"), String::from("v9"), String::from("1m"), String::from("OO"), String::from("Nl"), String::from("9l")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_319() {
    let k = 1;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "k0.FD.5A.bd.UI.a5.Ix.tj.Wf.WU.Wl.Vk.w1.QB.k9.VG.uu.tW.fa.vo.yI.8o.Ue.zg.qy",
         "k0.FD.5A.bd.UI.a5.Ix.tj.Wf.WU.Wl.Vk.w1.QB.k9.VG.uu.tW.fa.vo.yI.8o.Ue.zg.qy.jx.Zk.6t.AT.2I.PE.ta.VL.DC.9P.qW.lE.n3.U0.J1.ry.RG.uo.9d.eJ.aU.Hy.Sj.tp.U9.Fb.s3.j2.YI.cK.ST.gT.6s.ds.bl.Dv.Gy.HY.Hz.K0.Zb.cs.5s.yi.eL.gk.Yq.0f.yR.t3.8B.oM.3r.Cj.zf.pd.SZ.xS.HU.OB.sP.dw.DT.2v.ga.ib.hx.9l.pw.Wi.nt.rH.2j.yu.h9",
         vec![String::from("jx"), String::from("Zk"), String::from("6t"), String::from("AT"), String::from("2I"), String::from("PE"), String::from("ta"), String::from("VL"), String::from("DC"), String::from("9P"), String::from("qW"), String::from("lE"), String::from("n3"), String::from("U0"), String::from("J1"), String::from("ry"), String::from("RG"), String::from("uo"), String::from("9d"), String::from("eJ"), String::from("aU"), String::from("Hy"), String::from("Sj"), String::from("tp"), String::from("U9"), String::from("Fb"), String::from("s3"), String::from("j2"), String::from("YI"), String::from("cK"), String::from("ST"), String::from("gT"), String::from("6s"), String::from("ds"), String::from("bl"), String::from("Dv"), String::from("Gy"), String::from("HY"), String::from("Hz"), String::from("K0"), String::from("Zb"), String::from("cs"), String::from("5s"), String::from("yi"), String::from("eL"), String::from("gk"), String::from("Yq"), String::from("0f"), String::from("yR"), String::from("t3"), String::from("8B"), String::from("oM"), String::from("3r"), String::from("Cj"), String::from("zf"), String::from("pd"), String::from("SZ"), String::from("xS"), String::from("HU"), String::from("OB"), String::from("sP"), String::from("dw"), String::from("DT"), String::from("2v"), String::from("ga"), String::from("ib"), String::from("hx"), String::from("9l"), String::from("pw"), String::from("Wi"), String::from("nt"), String::from("rH"), String::from("2j"), String::from("yu"), String::from("h9")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_320() {
    let k = 1;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "2R.hc.V3.f9.Rr.Hr.wi.B7.zi.la.gL.To.4r.aN.Da.mc.Dr.aU.a8.uv.Sw.S3.Vn.cI.zJ.cD.7j.oL.SB.mn.u7.ZJ.Xz.Wv.CO.1Y.pW.7t.qt.D6.wO.ON.I8.PG.xp.7u.eB.dn.IS.Pw",
         "2R.hc.V3.f9.Rr.Hr.wi.B7.zi.la.gL.To.4r.aN.Da.mc.Dr.aU.a8.uv.Sw.S3.Vn.cI.zJ.cD.7j.oL.SB.mn.u7.ZJ.Xz.Wv.CO.1Y.pW.7t.qt.D6.wO.ON.I8.PG.xp.7u.eB.dn.IS.Pw.Qf.FG.vf.Mg.rp.3C.pS.oR.gj.tu.6y.Nj.uO.EC.Ht.Cq.FO.R5.jy.xN.vY.Xq.wH.v0.3j.L8.LJ.QI.3T.0f.3h.St.pA.Uv.uu.l7.ES.d8.tv.fc.uK.3s.Zn.Xv.pK.bh.Nb.Sj.Yt.3T",
         vec![String::from("Qf"), String::from("FG"), String::from("vf"), String::from("Mg"), String::from("rp"), String::from("3C"), String::from("pS"), String::from("oR"), String::from("gj"), String::from("tu"), String::from("6y"), String::from("Nj"), String::from("uO"), String::from("EC"), String::from("Ht"), String::from("Cq"), String::from("FO"), String::from("R5"), String::from("jy"), String::from("xN"), String::from("vY"), String::from("Xq"), String::from("wH"), String::from("v0"), String::from("3j"), String::from("L8"), String::from("LJ"), String::from("QI"), String::from("3T"), String::from("0f"), String::from("3h"), String::from("St"), String::from("pA"), String::from("Uv"), String::from("uu"), String::from("l7"), String::from("ES"), String::from("d8"), String::from("tv"), String::from("fc"), String::from("uK"), String::from("3s"), String::from("Zn"), String::from("Xv"), String::from("pK"), String::from("bh"), String::from("Nb"), String::from("Sj"), String::from("Yt"), String::from("3T")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_321() {
    let k = 1;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "yo.UB.jP.2E.g6.ta.Nr.FJ.Xr.qz.EP.x6.ug.u7.la.SP.ia.JQ.if.9x.l0.P8.ll.8O.g4.U8.qZ.AZ.PN.E1.fr.ks.Qk.Nw.r8.DB.z6.yS.Zk.dR.xu.Mf.6R.IO.g7.y5.6X.LS.iC.5C.gQ.YR.LT.ck.AY.t8.Xt.vl.Sv.j1.2K.dg.Gx.Us.gV.Y3.IM.iz.Pr.qp.2T.oJ.ar.kp.qc",
         "yo.UB.jP.2E.g6.ta.Nr.FJ.Xr.qz.EP.x6.ug.u7.la.SP.ia.JQ.if.9x.l0.P8.ll.8O.g4.U8.qZ.AZ.PN.E1.fr.ks.Qk.Nw.r8.DB.z6.yS.Zk.dR.xu.Mf.6R.IO.g7.y5.6X.LS.iC.5C.gQ.YR.LT.ck.AY.t8.Xt.vl.Sv.j1.2K.dg.Gx.Us.gV.Y3.IM.iz.Pr.qp.2T.oJ.ar.kp.qc.32.30.kA.9B.B3.BA.N7.WH.my.5j.3C.Gk.an.c6.2h.7G.fg.sz.Sk.eq.uj.4G.0c.E3.pZ",
         vec![String::from("32"), String::from("30"), String::from("kA"), String::from("9B"), String::from("B3"), String::from("BA"), String::from("N7"), String::from("WH"), String::from("my"), String::from("5j"), String::from("3C"), String::from("Gk"), String::from("an"), String::from("c6"), String::from("2h"), String::from("7G"), String::from("fg"), String::from("sz"), String::from("Sk"), String::from("eq"), String::from("uj"), String::from("4G"), String::from("0c"), String::from("E3"), String::from("pZ")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_322() {
    let k = 1;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Rj.IX.yd.RE.cb.Hq.zH.7o.NA.xp.2V.a7.Xq.O4.V8.hQ.oh.PO.0Y.FA.1i.TU.Kv.qq.Dj.fK.ki.pF.N0.Ty.wt.DS.0I.l2.Kg.Ev.hm.wA.Oz.CR.mK.Uc.3P.pA.n8.Av.eV.b9.jr.MM.Mr.kg.3J.yP.nc.ZH.0W.hS.VY.y4.M3.q9.GJ.fR.YE.59.NL.kj.oc.X5.vR.py.VN.LB.Lr.hh.cx.qR.Qv.if.l4.fr.Hj.6Q.7C.m0.Cy.86.mu.CN.nF.hE.VS.XM.BI.W8.LM.NZ",
         "Rj.IX.yd.RE.cb.Hq.zH.7o.NA.xp.2V.a7.Xq.O4.V8.hQ.oh.PO.0Y.FA.1i.TU.Kv.qq.Dj.fK.ki.pF.N0.Ty.wt.DS.0I.l2.Kg.Ev.hm.wA.Oz.CR.mK.Uc.3P.pA.n8.Av.eV.b9.jr.MM.Mr.kg.3J.yP.nc.ZH.0W.hS.VY.y4.M3.q9.GJ.fR.YE.59.NL.kj.oc.X5.vR.py.VN.LB.Lr.hh.cx.qR.Qv.if.l4.fr.Hj.6Q.7C.m0.Cy.86.mu.CN.nF.hE.VS.XM.BI.W8.LM.NZ.HF.FR",
         vec![String::from("HF"), String::from("FR")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_323() {
    let k = 1;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Tt.Dy.X3.Px.D8.hg.iD.eW.bY.PZ.V8.Cw.md.zM.2p.uM.Il.BX.Bo.Oz.2d.hr.7o.V6.9y.Zo.XL.fA.XZ.lu.2H.23.j9.u2.J9.e5.kU.bs.fC.WH.4Q.es.RL.NM.Oe.VS.ge.gZ.Fv.zT.tW.ka.4u.Hu.Nb.4w.J0.gR.s2.LL.9z.L2.eM.4J.XV.i1.QY.XS.hY.fF.R1.X9.MQ.xF.Fj.LY.lL.3l.9K.qj.JE.iZ.mU.8T.1A.x0.cn.80.Dk.w7.27.6m.4c.Ei.Wn.ph.9i.IB.mK",
         "Tt.Dy.X3.Px.D8.hg.iD.eW.bY.PZ.V8.Cw.md.zM.2p.uM.Il.BX.Bo.Oz.2d.hr.7o.V6.9y.Zo.XL.fA.XZ.lu.2H.23.j9.u2.J9.e5.kU.bs.fC.WH.4Q.es.RL.NM.Oe.VS.ge.gZ.Fv.zT.tW.ka.4u.Hu.Nb.4w.J0.gR.s2.LL.9z.L2.eM.4J.XV.i1.QY.XS.hY.fF.R1.X9.MQ.xF.Fj.LY.lL.3l.9K.qj.JE.iZ.mU.8T.1A.x0.cn.80.Dk.w7.27.6m.4c.Ei.Wn.ph.9i.IB.mK.Ih",
         vec![String::from("Ih")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_324() {
    let k = 1;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "aU",
         "aU.or",
         vec![String::from("or")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_325() {
    let k = 1;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "fP",
         "fP.aB.LH.Ju.HM",
         vec![String::from("aB"), String::from("LH"), String::from("Ju"), String::from("HM")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_326() {
    let k = 1;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "r7.Yq",
         "r7.Yq.nV.iV.44",
         vec![String::from("nV"), String::from("iV"), String::from("44")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_327() {
    let k = 1;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "yJ.Yi.Ox",
         "yJ.Yi.Ox.UP.Aj",
         vec![String::from("UP"), String::from("Aj")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_328() {
    let k = 1;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "pZ.w6.5H.Vb",
         "pZ.w6.5H.Vb.Pz",
         vec![String::from("Pz")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_329() {
    let k = 1;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "4H",
         "4H.RI.f5.mh.bq.1L.pm.Tw.Fq.F1",
         vec![String::from("RI"), String::from("f5"), String::from("mh"), String::from("bq"), String::from("1L"), String::from("pm"), String::from("Tw"), String::from("Fq"), String::from("F1")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_330() {
    let k = 1;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "ip.Uc",
         "ip.Uc.l8.Kr.Jj.2p.wE.wB.jg.hU",
         vec![String::from("l8"), String::from("Kr"), String::from("Jj"), String::from("2p"), String::from("wE"), String::from("wB"), String::from("jg"), String::from("hU")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_331() {
    let k = 1;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "cg.SN.IB.sP.aY",
         "cg.SN.IB.sP.aY.ME.0t.tk.L1.Kb",
         vec![String::from("ME"), String::from("0t"), String::from("tk"), String::from("L1"), String::from("Kb")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_332() {
    let k = 1;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "PX.Eo.jJ.1F.jT.rI.iI",
         "PX.Eo.jJ.1F.jT.rI.iI.Jn.RE.pD",
         vec![String::from("Jn"), String::from("RE"), String::from("pD")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_333() {
    let k = 1;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Y0.nZ.46.WR.hE.H3.li.8E",
         "Y0.nZ.46.WR.hE.H3.li.8E.Do.uv",
         vec![String::from("Do"), String::from("uv")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_334() {
    let k = 1;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "CG.Ol.4M.My.qk.gv.Ua.gh.ij",
         "CG.Ol.4M.My.qk.gv.Ua.gh.ij.08",
         vec![String::from("08")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_335() {
    let k = 1;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "B1",
         "B1.My.uZ.pT.Fx.xf.fw.GO.UC.Zv.Rs.YB.3J.Od.3j.ib.jT.WI.nB.dM.VM.eJ.GI.Z2.ZB.4f.qQ.gM.LE.pM.7I.TM.9K.Vr.kA.aT.Ec.BX.4O.Xa.X9.Tn.Dl.xh.Rm.uc.Q4.nP.x3.GL",
         vec![String::from("My"), String::from("uZ"), String::from("pT"), String::from("Fx"), String::from("xf"), String::from("fw"), String::from("GO"), String::from("UC"), String::from("Zv"), String::from("Rs"), String::from("YB"), String::from("3J"), String::from("Od"), String::from("3j"), String::from("ib"), String::from("jT"), String::from("WI"), String::from("nB"), String::from("dM"), String::from("VM"), String::from("eJ"), String::from("GI"), String::from("Z2"), String::from("ZB"), String::from("4f"), String::from("qQ"), String::from("gM"), String::from("LE"), String::from("pM"), String::from("7I"), String::from("TM"), String::from("9K"), String::from("Vr"), String::from("kA"), String::from("aT"), String::from("Ec"), String::from("BX"), String::from("4O"), String::from("Xa"), String::from("X9"), String::from("Tn"), String::from("Dl"), String::from("xh"), String::from("Rm"), String::from("uc"), String::from("Q4"), String::from("nP"), String::from("x3"), String::from("GL")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_336() {
    let k = 1;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "j9.s0",
         "j9.s0.wF.4V.4q.0X.cB.Em.8B.QW.uS.Ji.ma.nq.Mg.ze.An.Fr.oy.L6.kX.kA.Ga.6C.Ih.FK.p8.lb.LN.Rl.y4.Bh.t5.dx.gD.Ue.rF.8A.q0.MM.Fp.2R.6V.3d.uD.4d.Z9.BM.sO.bx",
         vec![String::from("wF"), String::from("4V"), String::from("4q"), String::from("0X"), String::from("cB"), String::from("Em"), String::from("8B"), String::from("QW"), String::from("uS"), String::from("Ji"), String::from("ma"), String::from("nq"), String::from("Mg"), String::from("ze"), String::from("An"), String::from("Fr"), String::from("oy"), String::from("L6"), String::from("kX"), String::from("kA"), String::from("Ga"), String::from("6C"), String::from("Ih"), String::from("FK"), String::from("p8"), String::from("lb"), String::from("LN"), String::from("Rl"), String::from("y4"), String::from("Bh"), String::from("t5"), String::from("dx"), String::from("gD"), String::from("Ue"), String::from("rF"), String::from("8A"), String::from("q0"), String::from("MM"), String::from("Fp"), String::from("2R"), String::from("6V"), String::from("3d"), String::from("uD"), String::from("4d"), String::from("Z9"), String::from("BM"), String::from("sO"), String::from("bx")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_337() {
    let k = 1;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "P4.fW.my.qG.D5.AT.zN.HO.jF.C5.UX.LM",
         "P4.fW.my.qG.D5.AT.zN.HO.jF.C5.UX.LM.2H.ff.Yb.DZ.Ph.mM.ry.cf.5B.6t.Xk.Dw.68.wI.6J.VQ.xR.8n.MS.NS.0I.zf.op.Wp.zw.Vk.fY.Jm.W3.Z1.MD.9B.RR.IY.Ew.Sk.Sf.Uc",
         vec![String::from("2H"), String::from("ff"), String::from("Yb"), String::from("DZ"), String::from("Ph"), String::from("mM"), String::from("ry"), String::from("cf"), String::from("5B"), String::from("6t"), String::from("Xk"), String::from("Dw"), String::from("68"), String::from("wI"), String::from("6J"), String::from("VQ"), String::from("xR"), String::from("8n"), String::from("MS"), String::from("NS"), String::from("0I"), String::from("zf"), String::from("op"), String::from("Wp"), String::from("zw"), String::from("Vk"), String::from("fY"), String::from("Jm"), String::from("W3"), String::from("Z1"), String::from("MD"), String::from("9B"), String::from("RR"), String::from("IY"), String::from("Ew"), String::from("Sk"), String::from("Sf"), String::from("Uc")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_338() {
    let k = 1;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "qc.2d.hV.HA.Ub.8s.jU.AK.63.mz.uV.zs.Wc.VF.8F.hK.9S.cB.lH.xM.v4.MT.Dd.To.nV",
         "qc.2d.hV.HA.Ub.8s.jU.AK.63.mz.uV.zs.Wc.VF.8F.hK.9S.cB.lH.xM.v4.MT.Dd.To.nV.HJ.MA.Bq.Ar.EU.4H.be.nM.v5.Ie.3w.oJ.tT.JL.s0.sx.ie.S8.5t.bc.h4.Yw.rK.nJ.E4",
         vec![String::from("HJ"), String::from("MA"), String::from("Bq"), String::from("Ar"), String::from("EU"), String::from("4H"), String::from("be"), String::from("nM"), String::from("v5"), String::from("Ie"), String::from("3w"), String::from("oJ"), String::from("tT"), String::from("JL"), String::from("s0"), String::from("sx"), String::from("ie"), String::from("S8"), String::from("5t"), String::from("bc"), String::from("h4"), String::from("Yw"), String::from("rK"), String::from("nJ"), String::from("E4")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_339() {
    let k = 1;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "9x.MI.HU.Sg.SZ.Ok.uF.Hu.3J.aK.U1.1V.pu.AA.F6.uZ.XH.gY.z7.IB.fQ.GI.Vx.OG.XT.kp.yh.iX.Xy.3V.eb.zc.6O.tw.Tf.8O.hG",
         "9x.MI.HU.Sg.SZ.Ok.uF.Hu.3J.aK.U1.1V.pu.AA.F6.uZ.XH.gY.z7.IB.fQ.GI.Vx.OG.XT.kp.yh.iX.Xy.3V.eb.zc.6O.tw.Tf.8O.hG.5z.Rj.1y.kl.tF.vj.BE.io.Sp.Td.f5.KB.g6",
         vec![String::from("5z"), String::from("Rj"), String::from("1y"), String::from("kl"), String::from("tF"), String::from("vj"), String::from("BE"), String::from("io"), String::from("Sp"), String::from("Td"), String::from("f5"), String::from("KB"), String::from("g6")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_340() {
    let k = 1;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "xv.3T.wb.D7.Ei.00.yR.P2.RU.nl.8m.NI.IO.zz.2d.mx.Bf.cf.RP.EV.68.1M.wg.QA.ZD.iO.Bk.pX.ve.x4.1n.6u.rp.W8.bt.W8.D3.R7.iI.g9.Q1.2Y.Dl.p1.G1.C3.GR.os",
         "xv.3T.wb.D7.Ei.00.yR.P2.RU.nl.8m.NI.IO.zz.2d.mx.Bf.cf.RP.EV.68.1M.wg.QA.ZD.iO.Bk.pX.ve.x4.1n.6u.rp.W8.bt.W8.D3.R7.iI.g9.Q1.2Y.Dl.p1.G1.C3.GR.os.Ld.Pu",
         vec![String::from("Ld"), String::from("Pu")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_341() {
    let k = 1;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "rO.R5.Z1.ui.xV.Rv.u9.ok.Gx.yC.wu.4N.RO.N1.5N.OZ.ls.56.p9.MN.G2.ch.Au.V7.7L.hi.ls.eJ.x1.nR.CC.9x.X2.hP.V6.xh.VK.5L.1r.C5.nQ.vH.Mb.Ni.9d.Ww.A3.US.CN",
         "rO.R5.Z1.ui.xV.Rv.u9.ok.Gx.yC.wu.4N.RO.N1.5N.OZ.ls.56.p9.MN.G2.ch.Au.V7.7L.hi.ls.eJ.x1.nR.CC.9x.X2.hP.V6.xh.VK.5L.1r.C5.nQ.vH.Mb.Ni.9d.Ww.A3.US.CN.Wh",
         vec![String::from("Wh")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_342() {
    let k = 1;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Kp",
         "Kp.HN.A7.hZ.Tm.oN.6W.mW.Vj.pz.XM.As.HA.0N.cu.x3.Ab.dF.8P.Qd.ZI.1B.L4.mG.e3.ut.xT.z6.Ev.Hd.OO.8q.2j.Zt.3J.52.pT.CB.jq.70.Uv.1n.Jg.OZ.1n.yZ.6i.YY.uJ.EG.z6.cv.nG.Gi.ML.Ah.6U.1f.BT.OQ.ef.k5.ai.iA.6m.R5.F2.fm.tG.En.Fh.0A.oL.xc.3l.kP.3A.H2.2l.Ge.RJ.xQ.VU.7G.a5.8l.gf.f6.hO.pv.FG.bx.KH.C2.uk.Sv.UV.hF.n2.vw",
         vec![String::from("HN"), String::from("A7"), String::from("hZ"), String::from("Tm"), String::from("oN"), String::from("6W"), String::from("mW"), String::from("Vj"), String::from("pz"), String::from("XM"), String::from("As"), String::from("HA"), String::from("0N"), String::from("cu"), String::from("x3"), String::from("Ab"), String::from("dF"), String::from("8P"), String::from("Qd"), String::from("ZI"), String::from("1B"), String::from("L4"), String::from("mG"), String::from("e3"), String::from("ut"), String::from("xT"), String::from("z6"), String::from("Ev"), String::from("Hd"), String::from("OO"), String::from("8q"), String::from("2j"), String::from("Zt"), String::from("3J"), String::from("52"), String::from("pT"), String::from("CB"), String::from("jq"), String::from("70"), String::from("Uv"), String::from("1n"), String::from("Jg"), String::from("OZ"), String::from("1n"), String::from("yZ"), String::from("6i"), String::from("YY"), String::from("uJ"), String::from("EG"), String::from("z6"), String::from("cv"), String::from("nG"), String::from("Gi"), String::from("ML"), String::from("Ah"), String::from("6U"), String::from("1f"), String::from("BT"), String::from("OQ"), String::from("ef"), String::from("k5"), String::from("ai"), String::from("iA"), String::from("6m"), String::from("R5"), String::from("F2"), String::from("fm"), String::from("tG"), String::from("En"), String::from("Fh"), String::from("0A"), String::from("oL"), String::from("xc"), String::from("3l"), String::from("kP"), String::from("3A"), String::from("H2"), String::from("2l"), String::from("Ge"), String::from("RJ"), String::from("xQ"), String::from("VU"), String::from("7G"), String::from("a5"), String::from("8l"), String::from("gf"), String::from("f6"), String::from("hO"), String::from("pv"), String::from("FG"), String::from("bx"), String::from("KH"), String::from("C2"), String::from("uk"), String::from("Sv"), String::from("UV"), String::from("hF"), String::from("n2"), String::from("vw")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_343() {
    let k = 1;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "6z.cV",
         "6z.cV.5T.H1.Sv.l2.EQ.GW.Mk.tf.BC.I5.0H.jo.8D.Mo.hK.Fl.Pp.g0.bv.g8.zx.1y.W7.tJ.nk.gT.Uq.do.pK.fT.Ns.pY.cE.H6.ep.5o.kb.X9.Vb.C9.Pm.3e.XN.73.TF.7Z.lt.BV.Mn.aZ.7L.1o.Us.iS.zy.AZ.8s.fy.Bm.ZZ.zi.YQ.bW.tr.US.1M.b5.e7.BC.LI.5n.uj.8j.w5.3v.2R.rh.o1.Gs.kv.d0.Vt.hb.ws.nF.T8.c5.Ja.og.1L.ML.o7.Qr.l9.Em.Tq.Mg.cC",
         vec![String::from("5T"), String::from("H1"), String::from("Sv"), String::from("l2"), String::from("EQ"), String::from("GW"), String::from("Mk"), String::from("tf"), String::from("BC"), String::from("I5"), String::from("0H"), String::from("jo"), String::from("8D"), String::from("Mo"), String::from("hK"), String::from("Fl"), String::from("Pp"), String::from("g0"), String::from("bv"), String::from("g8"), String::from("zx"), String::from("1y"), String::from("W7"), String::from("tJ"), String::from("nk"), String::from("gT"), String::from("Uq"), String::from("do"), String::from("pK"), String::from("fT"), String::from("Ns"), String::from("pY"), String::from("cE"), String::from("H6"), String::from("ep"), String::from("5o"), String::from("kb"), String::from("X9"), String::from("Vb"), String::from("C9"), String::from("Pm"), String::from("3e"), String::from("XN"), String::from("73"), String::from("TF"), String::from("7Z"), String::from("lt"), String::from("BV"), String::from("Mn"), String::from("aZ"), String::from("7L"), String::from("1o"), String::from("Us"), String::from("iS"), String::from("zy"), String::from("AZ"), String::from("8s"), String::from("fy"), String::from("Bm"), String::from("ZZ"), String::from("zi"), String::from("YQ"), String::from("bW"), String::from("tr"), String::from("US"), String::from("1M"), String::from("b5"), String::from("e7"), String::from("BC"), String::from("LI"), String::from("5n"), String::from("uj"), String::from("8j"), String::from("w5"), String::from("3v"), String::from("2R"), String::from("rh"), String::from("o1"), String::from("Gs"), String::from("kv"), String::from("d0"), String::from("Vt"), String::from("hb"), String::from("ws"), String::from("nF"), String::from("T8"), String::from("c5"), String::from("Ja"), String::from("og"), String::from("1L"), String::from("ML"), String::from("o7"), String::from("Qr"), String::from("l9"), String::from("Em"), String::from("Tq"), String::from("Mg"), String::from("cC")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_344() {
    let k = 1;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "wz.oQ.BF.3l.9l.rc.MD.vJ.2q.WM.cn.aV.Wo.59.gQ.Sf.kh.hW.OR.Bg.5j.0R.WL.yQ.O6",
         "wz.oQ.BF.3l.9l.rc.MD.vJ.2q.WM.cn.aV.Wo.59.gQ.Sf.kh.hW.OR.Bg.5j.0R.WL.yQ.O6.4s.LB.oR.v1.24.vg.kK.pJ.ip.LI.1x.rN.Wo.vv.1S.fb.l0.Yj.PE.wL.wq.zS.nP.6B.k2.rn.rg.As.m9.bH.pU.wX.N1.mN.j5.Bn.i5.NO.jn.AI.ey.zW.gG.rb.Mc.WI.TM.04.dS.I5.iQ.PF.ib.Z3.Et.YQ.zz.vN.I6.KM.l4.L3.2n.NO.X2.Vx.07.sP.uV.VV.8c.yf.55.pY.Sy",
         vec![String::from("4s"), String::from("LB"), String::from("oR"), String::from("v1"), String::from("24"), String::from("vg"), String::from("kK"), String::from("pJ"), String::from("ip"), String::from("LI"), String::from("1x"), String::from("rN"), String::from("Wo"), String::from("vv"), String::from("1S"), String::from("fb"), String::from("l0"), String::from("Yj"), String::from("PE"), String::from("wL"), String::from("wq"), String::from("zS"), String::from("nP"), String::from("6B"), String::from("k2"), String::from("rn"), String::from("rg"), String::from("As"), String::from("m9"), String::from("bH"), String::from("pU"), String::from("wX"), String::from("N1"), String::from("mN"), String::from("j5"), String::from("Bn"), String::from("i5"), String::from("NO"), String::from("jn"), String::from("AI"), String::from("ey"), String::from("zW"), String::from("gG"), String::from("rb"), String::from("Mc"), String::from("WI"), String::from("TM"), String::from("04"), String::from("dS"), String::from("I5"), String::from("iQ"), String::from("PF"), String::from("ib"), String::from("Z3"), String::from("Et"), String::from("YQ"), String::from("zz"), String::from("vN"), String::from("I6"), String::from("KM"), String::from("l4"), String::from("L3"), String::from("2n"), String::from("NO"), String::from("X2"), String::from("Vx"), String::from("07"), String::from("sP"), String::from("uV"), String::from("VV"), String::from("8c"), String::from("yf"), String::from("55"), String::from("pY"), String::from("Sy")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_345() {
    let k = 1;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "AC.qN.nb.Bd.BC.yx.iL.Yx.Fr.GV.UD.ac.bc.d9.R6.C8.wD.Ks.Jr.r5.XQ.sE.ss.Ou.RZ.rZ.zH.NZ.mB.fM.mJ.to.HK.3Z.za.BR.Jg.xK.uX.6b.FW.s8.Oj.e7.H7.At.Mn.XR.Le.Bm",
         "AC.qN.nb.Bd.BC.yx.iL.Yx.Fr.GV.UD.ac.bc.d9.R6.C8.wD.Ks.Jr.r5.XQ.sE.ss.Ou.RZ.rZ.zH.NZ.mB.fM.mJ.to.HK.3Z.za.BR.Jg.xK.uX.6b.FW.s8.Oj.e7.H7.At.Mn.XR.Le.Bm.wp.EL.wx.U0.if.uk.oR.n1.vz.Ch.o0.PA.OW.Dz.L3.AX.w1.Bq.lC.03.Ip.yY.hw.4q.eF.WM.j8.hb.yk.wF.Rm.iL.j2.Rn.es.bn.pf.FO.B7.Pf.kU.Js.nC.v6.LX.fF.t0.4g.KW.El",
         vec![String::from("wp"), String::from("EL"), String::from("wx"), String::from("U0"), String::from("if"), String::from("uk"), String::from("oR"), String::from("n1"), String::from("vz"), String::from("Ch"), String::from("o0"), String::from("PA"), String::from("OW"), String::from("Dz"), String::from("L3"), String::from("AX"), String::from("w1"), String::from("Bq"), String::from("lC"), String::from("03"), String::from("Ip"), String::from("yY"), String::from("hw"), String::from("4q"), String::from("eF"), String::from("WM"), String::from("j8"), String::from("hb"), String::from("yk"), String::from("wF"), String::from("Rm"), String::from("iL"), String::from("j2"), String::from("Rn"), String::from("es"), String::from("bn"), String::from("pf"), String::from("FO"), String::from("B7"), String::from("Pf"), String::from("kU"), String::from("Js"), String::from("nC"), String::from("v6"), String::from("LX"), String::from("fF"), String::from("t0"), String::from("4g"), String::from("KW"), String::from("El")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_346() {
    let k = 1;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "5N.iU.Ge.cg.43.aC.Py.RK.Sy.SF.M6.6r.M2.M1.VI.tR.iX.db.0D.ht.IK.ja.kf.Qj.dx.b1.7Z.vT.I7.AS.eA.rr.zF.ae.oN.Ah.9V.vE.W0.xS.h5.mw.Ur.Uh.ei.D3.tb.sQ.iB.K4.vK.Vo.P2.ur.Bs.wf.4F.2b.Pi.fA.9Z.B3.Ay.JU.4L.8O.P7.Mx.4s.uf.xp.ix.ss.cu.m2",
         "5N.iU.Ge.cg.43.aC.Py.RK.Sy.SF.M6.6r.M2.M1.VI.tR.iX.db.0D.ht.IK.ja.kf.Qj.dx.b1.7Z.vT.I7.AS.eA.rr.zF.ae.oN.Ah.9V.vE.W0.xS.h5.mw.Ur.Uh.ei.D3.tb.sQ.iB.K4.vK.Vo.P2.ur.Bs.wf.4F.2b.Pi.fA.9Z.B3.Ay.JU.4L.8O.P7.Mx.4s.uf.xp.ix.ss.cu.m2.G8.Kp.AI.Ui.0A.cz.ip.IG.a6.23.Ci.PE.hS.B7.2H.pO.dA.Tu.Vi.js.zV.Jh.Bo.1Z.l4",
         vec![String::from("G8"), String::from("Kp"), String::from("AI"), String::from("Ui"), String::from("0A"), String::from("cz"), String::from("ip"), String::from("IG"), String::from("a6"), String::from("23"), String::from("Ci"), String::from("PE"), String::from("hS"), String::from("B7"), String::from("2H"), String::from("pO"), String::from("dA"), String::from("Tu"), String::from("Vi"), String::from("js"), String::from("zV"), String::from("Jh"), String::from("Bo"), String::from("1Z"), String::from("l4")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_347() {
    let k = 1;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Dg.VN.5O.LZ.K1.uV.De.ow.qm.va.qC.Ih.GT.HO.kG.or.8L.fq.2j.pa.S2.Xe.sk.HI.gw.HB.XA.uv.MQ.D6.gH.l4.O4.xa.b0.gr.jN.Xr.hT.kN.Fa.aa.sZ.s0.xD.ZC.7o.MV.Jc.4y.3t.Wa.lL.Hh.UM.Yn.3k.8b.8L.Zn.G2.EB.mI.6X.40.4x.QF.c3.EM.ow.3j.iI.AJ.II.Bs.0a.rA.hX.IV.vv.Vt.fu.Gi.tw.b0.WO.Pq.SI.V2.Ds.h0.ke.hf.Ch.ZB.EN.2t.ez",
         "Dg.VN.5O.LZ.K1.uV.De.ow.qm.va.qC.Ih.GT.HO.kG.or.8L.fq.2j.pa.S2.Xe.sk.HI.gw.HB.XA.uv.MQ.D6.gH.l4.O4.xa.b0.gr.jN.Xr.hT.kN.Fa.aa.sZ.s0.xD.ZC.7o.MV.Jc.4y.3t.Wa.lL.Hh.UM.Yn.3k.8b.8L.Zn.G2.EB.mI.6X.40.4x.QF.c3.EM.ow.3j.iI.AJ.II.Bs.0a.rA.hX.IV.vv.Vt.fu.Gi.tw.b0.WO.Pq.SI.V2.Ds.h0.ke.hf.Ch.ZB.EN.2t.ez.BM.Tu",
         vec![String::from("BM"), String::from("Tu")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_348() {
    let k = 1;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "70.dA.9B.th.qX.Fa.SG.gu.71.QF.SH.fh.eU.NW.sO.LC.ww.EU.v8.w4.g7.Aw.93.9M.sB.Dw.7V.Ea.UO.7j.DC.N2.yX.q1.yW.Co.aW.Tq.mx.z4.5y.ub.Oh.DJ.bD.7D.cD.qG.9E.UQ.kJ.yF.ji.Sp.aw.W3.Sf.5A.3D.KA.KW.Ut.VF.39.dM.BH.ZZ.mS.QV.C4.kA.go.4V.1L.wG.OE.wg.0G.5h.7O.T4.eF.h1.uF.Lx.ol.rb.qU.h8.0k.CA.IU.0q.xG.jb.wx.VG.zM.pl",
         "70.dA.9B.th.qX.Fa.SG.gu.71.QF.SH.fh.eU.NW.sO.LC.ww.EU.v8.w4.g7.Aw.93.9M.sB.Dw.7V.Ea.UO.7j.DC.N2.yX.q1.yW.Co.aW.Tq.mx.z4.5y.ub.Oh.DJ.bD.7D.cD.qG.9E.UQ.kJ.yF.ji.Sp.aw.W3.Sf.5A.3D.KA.KW.Ut.VF.39.dM.BH.ZZ.mS.QV.C4.kA.go.4V.1L.wG.OE.wg.0G.5h.7O.T4.eF.h1.uF.Lx.ol.rb.qU.h8.0k.CA.IU.0q.xG.jb.wx.VG.zM.pl.RV",
         vec![String::from("RV")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_349() {
    let k = 2;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "us",
         "us.Mr",
         vec![String::from("Mr")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_350() {
    let k = 2;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "oM",
         "oM.ht.VI.cU.0b",
         vec![String::from("ht"), String::from("VI"), String::from("cU"), String::from("0b")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_351() {
    let k = 2;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Ss.1Q",
         "Ss.1Q.1L.Cv.9L",
         vec![String::from("1L"), String::from("Cv"), String::from("9L")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_352() {
    let k = 2;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "de.8b.xm",
         "de.8b.xm.kY.vQ",
         vec![String::from("kY"), String::from("vQ")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_353() {
    let k = 2;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "PI.sp.ZQ.2X",
         "PI.sp.ZQ.2X.sV",
         vec![String::from("sV")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_354() {
    let k = 2;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Ae",
         "Ae.yr.ig.i8.BX.Bg.71.an.kW.3F",
         vec![String::from("yr"), String::from("ig"), String::from("i8"), String::from("BX"), String::from("Bg"), String::from("71"), String::from("an"), String::from("kW"), String::from("3F")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_355() {
    let k = 2;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "zt.Ty",
         "zt.Ty.vX.No.Ag.f2.xn.PX.xG.Bj",
         vec![String::from("vX"), String::from("No"), String::from("Ag"), String::from("f2"), String::from("xn"), String::from("PX"), String::from("xG"), String::from("Bj")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_356() {
    let k = 2;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "7H.1K.qV.m8.T4",
         "7H.1K.qV.m8.T4.OF.tZ.Yg.26.4o",
         vec![String::from("OF"), String::from("tZ"), String::from("Yg"), String::from("26"), String::from("4o")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_357() {
    let k = 2;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "mD.X5.iE.uG.6x.o3.ko",
         "mD.X5.iE.uG.6x.o3.ko.pe.m0.PE",
         vec![String::from("pe"), String::from("m0"), String::from("PE")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_358() {
    let k = 2;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "oO.nD.mx.4B.W7.3o.hv.02",
         "oO.nD.mx.4B.W7.3o.hv.02.x5.oq",
         vec![String::from("x5"), String::from("oq")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_359() {
    let k = 2;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "4v.IH.gK.PJ.Fs.bF.IR.cF.Lh",
         "4v.IH.gK.PJ.Fs.bF.IR.cF.Lh.ZW",
         vec![String::from("ZW")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_360() {
    let k = 2;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Cv",
         "Cv.Lg.1q.LV.ln.UP.6d.Iv.hZ.E5.Vb.1n.oX.jU.x1.KJ.pl.dt.WY.Pv.NH.4a.i6.m7.Hh.fA.du.dY.2t.Ec.BM.Od.Su.dA.Lv.sk.kd.lm.Ka.rY.7O.KV.Hz.Ic.tv.NO.dq.sQ.23.Xh",
         vec![String::from("Lg"), String::from("1q"), String::from("LV"), String::from("ln"), String::from("UP"), String::from("6d"), String::from("Iv"), String::from("hZ"), String::from("E5"), String::from("Vb"), String::from("1n"), String::from("oX"), String::from("jU"), String::from("x1"), String::from("KJ"), String::from("pl"), String::from("dt"), String::from("WY"), String::from("Pv"), String::from("NH"), String::from("4a"), String::from("i6"), String::from("m7"), String::from("Hh"), String::from("fA"), String::from("du"), String::from("dY"), String::from("2t"), String::from("Ec"), String::from("BM"), String::from("Od"), String::from("Su"), String::from("dA"), String::from("Lv"), String::from("sk"), String::from("kd"), String::from("lm"), String::from("Ka"), String::from("rY"), String::from("7O"), String::from("KV"), String::from("Hz"), String::from("Ic"), String::from("tv"), String::from("NO"), String::from("dq"), String::from("sQ"), String::from("23"), String::from("Xh")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_361() {
    let k = 2;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Qi.OS",
         "Qi.OS.WH.I4.CO.rp.Oc.hX.LW.g8.gK.ao.Jo.Ny.6H.K4.Pn.4V.2W.so.8Z.s9.pp.T2.ul.Ym.iW.S0.RN.f0.Qf.km.RO.g7.5m.rj.DE.Mv.Ca.kt.Id.mi.3x.rT.In.lL.Ep.Nt.y0.v3",
         vec![String::from("WH"), String::from("I4"), String::from("CO"), String::from("rp"), String::from("Oc"), String::from("hX"), String::from("LW"), String::from("g8"), String::from("gK"), String::from("ao"), String::from("Jo"), String::from("Ny"), String::from("6H"), String::from("K4"), String::from("Pn"), String::from("4V"), String::from("2W"), String::from("so"), String::from("8Z"), String::from("s9"), String::from("pp"), String::from("T2"), String::from("ul"), String::from("Ym"), String::from("iW"), String::from("S0"), String::from("RN"), String::from("f0"), String::from("Qf"), String::from("km"), String::from("RO"), String::from("g7"), String::from("5m"), String::from("rj"), String::from("DE"), String::from("Mv"), String::from("Ca"), String::from("kt"), String::from("Id"), String::from("mi"), String::from("3x"), String::from("rT"), String::from("In"), String::from("lL"), String::from("Ep"), String::from("Nt"), String::from("y0"), String::from("v3")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_362() {
    let k = 2;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "YF.Vl.5J.oi.FO.bb.zT.xf.QF.E5.sj.rh",
         "YF.Vl.5J.oi.FO.bb.zT.xf.QF.E5.sj.rh.0N.UI.7v.dr.Qj.sa.nY.Td.Qu.x3.YP.w1.AH.ZV.AW.R1.JX.uC.PA.jO.Vy.JB.Dc.Fr.Il.OQ.Hq.Sb.aw.ja.Mk.aV.7M.ZJ.XT.Ie.H3.IV",
         vec![String::from("0N"), String::from("UI"), String::from("7v"), String::from("dr"), String::from("Qj"), String::from("sa"), String::from("nY"), String::from("Td"), String::from("Qu"), String::from("x3"), String::from("YP"), String::from("w1"), String::from("AH"), String::from("ZV"), String::from("AW"), String::from("R1"), String::from("JX"), String::from("uC"), String::from("PA"), String::from("jO"), String::from("Vy"), String::from("JB"), String::from("Dc"), String::from("Fr"), String::from("Il"), String::from("OQ"), String::from("Hq"), String::from("Sb"), String::from("aw"), String::from("ja"), String::from("Mk"), String::from("aV"), String::from("7M"), String::from("ZJ"), String::from("XT"), String::from("Ie"), String::from("H3"), String::from("IV")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_363() {
    let k = 2;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "W2.4b.6w.2X.tJ.l1.3F.Us.qk.VK.z6.cO.Vq.ma.W6.Yy.WC.cI.Dz.WM.Ko.fB.9t.bo.QP",
         "W2.4b.6w.2X.tJ.l1.3F.Us.qk.VK.z6.cO.Vq.ma.W6.Yy.WC.cI.Dz.WM.Ko.fB.9t.bo.QP.hl.gW.hC.OK.Ny.pC.MT.6d.NI.ub.iE.QA.UH.JM.Qj.kW.9j.2f.bx.NA.cC.R9.7F.u9.TN",
         vec![String::from("hl"), String::from("gW"), String::from("hC"), String::from("OK"), String::from("Ny"), String::from("pC"), String::from("MT"), String::from("6d"), String::from("NI"), String::from("ub"), String::from("iE"), String::from("QA"), String::from("UH"), String::from("JM"), String::from("Qj"), String::from("kW"), String::from("9j"), String::from("2f"), String::from("bx"), String::from("NA"), String::from("cC"), String::from("R9"), String::from("7F"), String::from("u9"), String::from("TN")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_364() {
    let k = 2;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "B2.te.N4.Zb.Kk.od.kR.nx.mV.YY.Nb.My.sU.aA.go.Sx.Q9.Vs.pV.v7.mY.wP.B8.QK.nj.dX.g7.Ry.gS.Cu.R1.L4.lq.Px.Qy.9i.tZ",
         "B2.te.N4.Zb.Kk.od.kR.nx.mV.YY.Nb.My.sU.aA.go.Sx.Q9.Vs.pV.v7.mY.wP.B8.QK.nj.dX.g7.Ry.gS.Cu.R1.L4.lq.Px.Qy.9i.tZ.yh.An.Dh.iL.oA.ev.1u.KT.oU.DW.4T.pc.3G",
         vec![String::from("yh"), String::from("An"), String::from("Dh"), String::from("iL"), String::from("oA"), String::from("ev"), String::from("1u"), String::from("KT"), String::from("oU"), String::from("DW"), String::from("4T"), String::from("pc"), String::from("3G")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_365() {
    let k = 2;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "XE.ai.bJ.E8.4q.ca.KS.7Y.kp.PA.N4.a5.5p.dL.Id.8G.oa.B2.Vn.JA.iO.JN.4z.Dc.Lb.mI.f8.xg.3C.q8.Nt.v4.gG.Ih.TN.hD.01.Yl.Cs.aJ.BE.Oe.sC.3X.oU.Mi.dY.2B",
         "XE.ai.bJ.E8.4q.ca.KS.7Y.kp.PA.N4.a5.5p.dL.Id.8G.oa.B2.Vn.JA.iO.JN.4z.Dc.Lb.mI.f8.xg.3C.q8.Nt.v4.gG.Ih.TN.hD.01.Yl.Cs.aJ.BE.Oe.sC.3X.oU.Mi.dY.2B.G5.6k",
         vec![String::from("G5"), String::from("6k")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_366() {
    let k = 2;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "L6.wT.Oq.hI.dL.yu.WB.Ol.M8.oY.g4.7z.Eo.Eb.SC.EB.of.io.ei.Fj.Tw.Pz.oT.gn.G3.uH.C5.dB.Zk.Mx.Ef.nD.50.VQ.4U.c7.Oy.2K.rC.6R.28.YC.Bx.4K.Wa.bH.ZU.ep.qV",
         "L6.wT.Oq.hI.dL.yu.WB.Ol.M8.oY.g4.7z.Eo.Eb.SC.EB.of.io.ei.Fj.Tw.Pz.oT.gn.G3.uH.C5.dB.Zk.Mx.Ef.nD.50.VQ.4U.c7.Oy.2K.rC.6R.28.YC.Bx.4K.Wa.bH.ZU.ep.qV.EC",
         vec![String::from("EC")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_367() {
    let k = 2;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Xf",
         "Xf.Kh.Qj.h8.Bs.1g.a1.oE.qB.Vy.UY.Dn.6G.ul.TF.iL.LH.JD.sm.a2.8c.Lz.yq.Iy.9y.ne.fL.91.VD.uq.G0.sZ.DQ.hc.4F.a3.7b.GU.4o.9m.wH.EO.ib.Kw.4a.Da.jL.mQ.5L.hb.gX.rO.XD.71.yp.gZ.Co.IS.HI.Ar.8G.Vi.Qs.P7.Nt.qE.wg.nA.OM.Xd.ot.Ja.EC.2X.ka.cm.N6.ke.gs.tY.q0.C0.L5.Id.VU.5U.pO.T8.Mg.UO.CW.ZV.lW.u9.ZE.Ox.Yh.oE.R1.Dm",
         vec![String::from("Kh"), String::from("Qj"), String::from("h8"), String::from("Bs"), String::from("1g"), String::from("a1"), String::from("oE"), String::from("qB"), String::from("Vy"), String::from("UY"), String::from("Dn"), String::from("6G"), String::from("ul"), String::from("TF"), String::from("iL"), String::from("LH"), String::from("JD"), String::from("sm"), String::from("a2"), String::from("8c"), String::from("Lz"), String::from("yq"), String::from("Iy"), String::from("9y"), String::from("ne"), String::from("fL"), String::from("91"), String::from("VD"), String::from("uq"), String::from("G0"), String::from("sZ"), String::from("DQ"), String::from("hc"), String::from("4F"), String::from("a3"), String::from("7b"), String::from("GU"), String::from("4o"), String::from("9m"), String::from("wH"), String::from("EO"), String::from("ib"), String::from("Kw"), String::from("4a"), String::from("Da"), String::from("jL"), String::from("mQ"), String::from("5L"), String::from("hb"), String::from("gX"), String::from("rO"), String::from("XD"), String::from("71"), String::from("yp"), String::from("gZ"), String::from("Co"), String::from("IS"), String::from("HI"), String::from("Ar"), String::from("8G"), String::from("Vi"), String::from("Qs"), String::from("P7"), String::from("Nt"), String::from("qE"), String::from("wg"), String::from("nA"), String::from("OM"), String::from("Xd"), String::from("ot"), String::from("Ja"), String::from("EC"), String::from("2X"), String::from("ka"), String::from("cm"), String::from("N6"), String::from("ke"), String::from("gs"), String::from("tY"), String::from("q0"), String::from("C0"), String::from("L5"), String::from("Id"), String::from("VU"), String::from("5U"), String::from("pO"), String::from("T8"), String::from("Mg"), String::from("UO"), String::from("CW"), String::from("ZV"), String::from("lW"), String::from("u9"), String::from("ZE"), String::from("Ox"), String::from("Yh"), String::from("oE"), String::from("R1"), String::from("Dm")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_368() {
    let k = 2;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "do.Eg",
         "do.Eg.Cq.60.fb.fQ.kJ.wK.zb.4Q.xf.I2.vJ.Qo.Y9.iU.CO.8V.oW.w7.7F.1R.TQ.cF.Nj.S1.vp.ID.3A.I9.aK.Lx.3I.Cl.3V.gP.45.v2.J6.8G.LK.2h.Tb.YG.Jk.56.NT.MJ.C0.nr.Ke.y7.2E.z5.9b.GA.cR.Ln.7C.zx.0u.7n.jf.oS.7n.0V.EQ.6N.Ww.iE.FU.iG.2f.IZ.JL.lP.Uc.Gq.w7.cY.ga.bt.7D.oj.YP.9x.Mp.cO.vR.Rz.eH.Rb.w5.rw.5v.P2.ub.MH.B0.I3",
         vec![String::from("Cq"), String::from("60"), String::from("fb"), String::from("fQ"), String::from("kJ"), String::from("wK"), String::from("zb"), String::from("4Q"), String::from("xf"), String::from("I2"), String::from("vJ"), String::from("Qo"), String::from("Y9"), String::from("iU"), String::from("CO"), String::from("8V"), String::from("oW"), String::from("w7"), String::from("7F"), String::from("1R"), String::from("TQ"), String::from("cF"), String::from("Nj"), String::from("S1"), String::from("vp"), String::from("ID"), String::from("3A"), String::from("I9"), String::from("aK"), String::from("Lx"), String::from("3I"), String::from("Cl"), String::from("3V"), String::from("gP"), String::from("45"), String::from("v2"), String::from("J6"), String::from("8G"), String::from("LK"), String::from("2h"), String::from("Tb"), String::from("YG"), String::from("Jk"), String::from("56"), String::from("NT"), String::from("MJ"), String::from("C0"), String::from("nr"), String::from("Ke"), String::from("y7"), String::from("2E"), String::from("z5"), String::from("9b"), String::from("GA"), String::from("cR"), String::from("Ln"), String::from("7C"), String::from("zx"), String::from("0u"), String::from("7n"), String::from("jf"), String::from("oS"), String::from("7n"), String::from("0V"), String::from("EQ"), String::from("6N"), String::from("Ww"), String::from("iE"), String::from("FU"), String::from("iG"), String::from("2f"), String::from("IZ"), String::from("JL"), String::from("lP"), String::from("Uc"), String::from("Gq"), String::from("w7"), String::from("cY"), String::from("ga"), String::from("bt"), String::from("7D"), String::from("oj"), String::from("YP"), String::from("9x"), String::from("Mp"), String::from("cO"), String::from("vR"), String::from("Rz"), String::from("eH"), String::from("Rb"), String::from("w5"), String::from("rw"), String::from("5v"), String::from("P2"), String::from("ub"), String::from("MH"), String::from("B0"), String::from("I3")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_369() {
    let k = 2;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "1h.Hs.Ng.w8.0P.1e.vx.tR.F6.YY.gR.M6.Bq.Mk.lE.97.rs.Qw.Qx.Rn.NT.sP.qU.V3.mj",
         "1h.Hs.Ng.w8.0P.1e.vx.tR.F6.YY.gR.M6.Bq.Mk.lE.97.rs.Qw.Qx.Rn.NT.sP.qU.V3.mj.2z.um.yM.oV.N7.BS.O2.8W.I3.Ut.dk.5Y.TG.FE.W2.hX.w8.el.AN.2J.JN.dg.TI.9M.wQ.SS.OU.5q.ny.UX.SK.DI.Qk.ii.tK.WE.O8.HY.GF.ga.h3.Nr.tQ.FJ.HP.b2.FW.O7.pU.8d.gc.Dl.UF.1D.wA.6R.Av.pH.mN.TI.iA.kb.vJ.hL.Cp.6s.5l.JU.7v.r2.dm.Ck.4O.Ab.kT",
         vec![String::from("2z"), String::from("um"), String::from("yM"), String::from("oV"), String::from("N7"), String::from("BS"), String::from("O2"), String::from("8W"), String::from("I3"), String::from("Ut"), String::from("dk"), String::from("5Y"), String::from("TG"), String::from("FE"), String::from("W2"), String::from("hX"), String::from("w8"), String::from("el"), String::from("AN"), String::from("2J"), String::from("JN"), String::from("dg"), String::from("TI"), String::from("9M"), String::from("wQ"), String::from("SS"), String::from("OU"), String::from("5q"), String::from("ny"), String::from("UX"), String::from("SK"), String::from("DI"), String::from("Qk"), String::from("ii"), String::from("tK"), String::from("WE"), String::from("O8"), String::from("HY"), String::from("GF"), String::from("ga"), String::from("h3"), String::from("Nr"), String::from("tQ"), String::from("FJ"), String::from("HP"), String::from("b2"), String::from("FW"), String::from("O7"), String::from("pU"), String::from("8d"), String::from("gc"), String::from("Dl"), String::from("UF"), String::from("1D"), String::from("wA"), String::from("6R"), String::from("Av"), String::from("pH"), String::from("mN"), String::from("TI"), String::from("iA"), String::from("kb"), String::from("vJ"), String::from("hL"), String::from("Cp"), String::from("6s"), String::from("5l"), String::from("JU"), String::from("7v"), String::from("r2"), String::from("dm"), String::from("Ck"), String::from("4O"), String::from("Ab"), String::from("kT")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_370() {
    let k = 2;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "HO.iq.4l.rV.WR.bg.JK.wq.rP.Jw.dX.z0.HM.2J.Vh.Xn.rp.8W.oE.BL.mF.Mk.Mx.PN.2V.gw.14.J7.1q.j6.WI.UH.6o.eU.Zy.Es.08.uF.Dc.w5.HW.ia.iz.Rv.zz.4j.Y6.gL.YW.2u",
         "HO.iq.4l.rV.WR.bg.JK.wq.rP.Jw.dX.z0.HM.2J.Vh.Xn.rp.8W.oE.BL.mF.Mk.Mx.PN.2V.gw.14.J7.1q.j6.WI.UH.6o.eU.Zy.Es.08.uF.Dc.w5.HW.ia.iz.Rv.zz.4j.Y6.gL.YW.2u.Dy.25.qw.Ey.6g.P7.sG.vf.ng.J3.yN.aN.Ud.nq.UL.En.l5.uX.a6.r7.jA.nb.tv.K2.Ba.cB.rq.hx.gT.0J.Gv.ZI.i8.ra.Yg.xN.ZP.yf.ig.Oo.Gv.89.vO.kM.jZ.ks.wD.ce.Sy.X0",
         vec![String::from("Dy"), String::from("25"), String::from("qw"), String::from("Ey"), String::from("6g"), String::from("P7"), String::from("sG"), String::from("vf"), String::from("ng"), String::from("J3"), String::from("yN"), String::from("aN"), String::from("Ud"), String::from("nq"), String::from("UL"), String::from("En"), String::from("l5"), String::from("uX"), String::from("a6"), String::from("r7"), String::from("jA"), String::from("nb"), String::from("tv"), String::from("K2"), String::from("Ba"), String::from("cB"), String::from("rq"), String::from("hx"), String::from("gT"), String::from("0J"), String::from("Gv"), String::from("ZI"), String::from("i8"), String::from("ra"), String::from("Yg"), String::from("xN"), String::from("ZP"), String::from("yf"), String::from("ig"), String::from("Oo"), String::from("Gv"), String::from("89"), String::from("vO"), String::from("kM"), String::from("jZ"), String::from("ks"), String::from("wD"), String::from("ce"), String::from("Sy"), String::from("X0")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_371() {
    let k = 2;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "IH.1R.yE.rE.iq.8d.ug.Ra.jF.9K.rE.vz.gV.Qm.gP.BK.pH.cF.ek.FD.qf.5J.MO.tG.Kj.lF.3k.Hi.6B.st.TV.Hd.kO.sp.nn.Q1.Ex.1F.86.cc.Gg.et.Ml.ef.EO.x0.3x.kn.Ro.lQ.69.Dy.ex.hn.qa.Nr.fO.Kp.Sg.DV.Qc.K2.tM.WR.Tu.Se.jB.w8.aw.85.XC.K6.HH.xH.wu",
         "IH.1R.yE.rE.iq.8d.ug.Ra.jF.9K.rE.vz.gV.Qm.gP.BK.pH.cF.ek.FD.qf.5J.MO.tG.Kj.lF.3k.Hi.6B.st.TV.Hd.kO.sp.nn.Q1.Ex.1F.86.cc.Gg.et.Ml.ef.EO.x0.3x.kn.Ro.lQ.69.Dy.ex.hn.qa.Nr.fO.Kp.Sg.DV.Qc.K2.tM.WR.Tu.Se.jB.w8.aw.85.XC.K6.HH.xH.wu.ZS.Ei.fj.u6.ZP.lR.Q9.oU.tc.tU.53.a3.o0.cG.mQ.b4.bV.LL.Oy.E5.GW.Dh.R4.oh.Vl",
         vec![String::from("ZS"), String::from("Ei"), String::from("fj"), String::from("u6"), String::from("ZP"), String::from("lR"), String::from("Q9"), String::from("oU"), String::from("tc"), String::from("tU"), String::from("53"), String::from("a3"), String::from("o0"), String::from("cG"), String::from("mQ"), String::from("b4"), String::from("bV"), String::from("LL"), String::from("Oy"), String::from("E5"), String::from("GW"), String::from("Dh"), String::from("R4"), String::from("oh"), String::from("Vl")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_372() {
    let k = 2;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "5U.ly.U2.Ah.DQ.32.f3.cx.Ew.aV.zr.ER.tY.Lk.4T.oU.Wh.L1.5L.Rz.sX.xR.DW.D7.Q8.VD.2i.pf.hp.jW.Wa.RX.NO.5s.6n.H0.FT.UU.Zr.Bb.pz.vY.c2.NC.r2.7Z.wq.ZU.1e.6P.CM.Y4.5e.Xi.N4.K9.og.Fa.Uv.4Z.w8.gk.22.sn.rb.Gt.9V.1m.NE.2X.0V.Oy.BR.iJ.Y6.fR.qx.56.fh.BM.KY.pT.FI.Ye.ZN.bE.D8.gB.6O.yM.KV.rG.I5.gJ.u2.Oe.b1.2v",
         "5U.ly.U2.Ah.DQ.32.f3.cx.Ew.aV.zr.ER.tY.Lk.4T.oU.Wh.L1.5L.Rz.sX.xR.DW.D7.Q8.VD.2i.pf.hp.jW.Wa.RX.NO.5s.6n.H0.FT.UU.Zr.Bb.pz.vY.c2.NC.r2.7Z.wq.ZU.1e.6P.CM.Y4.5e.Xi.N4.K9.og.Fa.Uv.4Z.w8.gk.22.sn.rb.Gt.9V.1m.NE.2X.0V.Oy.BR.iJ.Y6.fR.qx.56.fh.BM.KY.pT.FI.Ye.ZN.bE.D8.gB.6O.yM.KV.rG.I5.gJ.u2.Oe.b1.2v.Ct.HL",
         vec![String::from("Ct"), String::from("HL")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_373() {
    let k = 2;
    let gamma = 1;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Yh.yc.LH.a2.AY.HF.g0.e2.Vd.co.fh.DU.KR.6H.Mj.dj.VD.vS.5t.yA.Ag.AO.1z.eH.wQ.WF.Zp.zX.29.XZ.mW.mo.RV.dX.wB.6z.bP.yp.YJ.bK.AK.PK.OM.Hl.fW.8p.CG.R3.Rg.VT.Hg.Y2.Co.SA.H8.Tc.gt.rK.bO.pN.Nc.vc.eL.4g.n8.OX.au.hZ.JM.xf.2L.RN.ZR.3G.Qk.Zo.lM.b6.QU.6y.SR.uP.ce.XO.al.zu.pJ.dd.Oz.vV.2Y.jR.PV.dF.QR.0Y.bC.Gc.IM",
         "Yh.yc.LH.a2.AY.HF.g0.e2.Vd.co.fh.DU.KR.6H.Mj.dj.VD.vS.5t.yA.Ag.AO.1z.eH.wQ.WF.Zp.zX.29.XZ.mW.mo.RV.dX.wB.6z.bP.yp.YJ.bK.AK.PK.OM.Hl.fW.8p.CG.R3.Rg.VT.Hg.Y2.Co.SA.H8.Tc.gt.rK.bO.pN.Nc.vc.eL.4g.n8.OX.au.hZ.JM.xf.2L.RN.ZR.3G.Qk.Zo.lM.b6.QU.6y.SR.uP.ce.XO.al.zu.pJ.dd.Oz.vV.2Y.jR.PV.dF.QR.0Y.bC.Gc.IM.am",
         vec![String::from("am")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_374() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "vp",
         "vp.t3",
         vec![String::from("t3")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_375() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Cq",
         "Cq.1U.ve.IY.D8",
         vec![String::from("1U"), String::from("ve"), String::from("IY"), String::from("D8")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_376() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "v7.CB",
         "v7.CB.GD.Dc.6H",
         vec![String::from("GD"), String::from("Dc"), String::from("6H")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_377() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "rG.VJ.XX",
         "rG.VJ.XX.Z3.UL",
         vec![String::from("Z3"), String::from("UL")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_378() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Qn.i7.Kj.f3",
         "Qn.i7.Kj.f3.oM",
         vec![String::from("oM")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_379() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "6M",
         "6M.R5.72.lU.n4.IQ.77.ub.gd.wM",
         vec![String::from("R5"), String::from("72"), String::from("lU"), String::from("n4"), String::from("IQ"), String::from("77"), String::from("ub"), String::from("gd"), String::from("wM")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_380() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "PC.B6",
         "PC.B6.FF.d9.AR.MA.WR.Oy.Sc.wx",
         vec![String::from("FF"), String::from("d9"), String::from("AR"), String::from("MA"), String::from("WR"), String::from("Oy"), String::from("Sc"), String::from("wx")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_381() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "m9.vy.EY.9R.fK",
         "m9.vy.EY.9R.fK.yJ.mU.PX.NW.VF",
         vec![String::from("yJ"), String::from("mU"), String::from("PX"), String::from("NW"), String::from("VF")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_382() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "9Q.BY.Yu.Dm.LU.9a.1i",
         "9Q.BY.Yu.Dm.LU.9a.1i.Bs.vh.bx",
         vec![String::from("Bs"), String::from("vh"), String::from("bx")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_383() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "lb.2H.W6.Bd.U3.Wm.5E.WZ",
         "lb.2H.W6.Bd.U3.Wm.5E.WZ.FY.dm",
         vec![String::from("FY"), String::from("dm")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_384() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "gk.CI.jF.EN.Ih.Gk.XM.Hw.f1",
         "gk.CI.jF.EN.Ih.Gk.XM.Hw.f1.6q",
         vec![String::from("6q")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_385() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Ar",
         "Ar.UZ.pb.Sh.tv.t6.gb.Ly.nh.nY.Rg.zg.fa.VM.pr.QS.NM.77.Ga.F6.nF.6X.aJ.xf.vM.FZ.AO.kc.dx.9E.wH.dq.Kn.M4.qg.Sc.Ro.Tn.zr.IQ.DU.bs.Es.2H.HC.83.3P.nb.8r.er",
         vec![String::from("UZ"), String::from("pb"), String::from("Sh"), String::from("tv"), String::from("t6"), String::from("gb"), String::from("Ly"), String::from("nh"), String::from("nY"), String::from("Rg"), String::from("zg"), String::from("fa"), String::from("VM"), String::from("pr"), String::from("QS"), String::from("NM"), String::from("77"), String::from("Ga"), String::from("F6"), String::from("nF"), String::from("6X"), String::from("aJ"), String::from("xf"), String::from("vM"), String::from("FZ"), String::from("AO"), String::from("kc"), String::from("dx"), String::from("9E"), String::from("wH"), String::from("dq"), String::from("Kn"), String::from("M4"), String::from("qg"), String::from("Sc"), String::from("Ro"), String::from("Tn"), String::from("zr"), String::from("IQ"), String::from("DU"), String::from("bs"), String::from("Es"), String::from("2H"), String::from("HC"), String::from("83"), String::from("3P"), String::from("nb"), String::from("8r"), String::from("er")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_386() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "ZY.ae",
         "ZY.ae.PB.9X.8X.Yq.lA.fx.zD.SR.38.OI.39.1B.A5.Ey.Fg.ky.cR.JR.7g.AT.ct.RJ.9F.nw.Ve.RK.yI.aX.g3.Pc.Qr.6O.jD.ss.i0.El.wM.JE.Vk.9R.Dk.sK.RK.Uv.oN.cN.QT.2E",
         vec![String::from("PB"), String::from("9X"), String::from("8X"), String::from("Yq"), String::from("lA"), String::from("fx"), String::from("zD"), String::from("SR"), String::from("38"), String::from("OI"), String::from("39"), String::from("1B"), String::from("A5"), String::from("Ey"), String::from("Fg"), String::from("ky"), String::from("cR"), String::from("JR"), String::from("7g"), String::from("AT"), String::from("ct"), String::from("RJ"), String::from("9F"), String::from("nw"), String::from("Ve"), String::from("RK"), String::from("yI"), String::from("aX"), String::from("g3"), String::from("Pc"), String::from("Qr"), String::from("6O"), String::from("jD"), String::from("ss"), String::from("i0"), String::from("El"), String::from("wM"), String::from("JE"), String::from("Vk"), String::from("9R"), String::from("Dk"), String::from("sK"), String::from("RK"), String::from("Uv"), String::from("oN"), String::from("cN"), String::from("QT"), String::from("2E")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_387() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "EW.qZ.bu.Jv.PB.vT.dC.Xj.rU.oL.bh.BI",
         "EW.qZ.bu.Jv.PB.vT.dC.Xj.rU.oL.bh.BI.aS.zp.uz.Wf.1P.ao.R2.uG.a3.5X.bo.fX.Of.DA.LB.9i.Wp.hb.IE.Al.z0.Bv.Fi.1G.W8.Sx.E9.rW.fe.mz.6I.bO.ax.t8.Qx.5K.uf.xc",
         vec![String::from("aS"), String::from("zp"), String::from("uz"), String::from("Wf"), String::from("1P"), String::from("ao"), String::from("R2"), String::from("uG"), String::from("a3"), String::from("5X"), String::from("bo"), String::from("fX"), String::from("Of"), String::from("DA"), String::from("LB"), String::from("9i"), String::from("Wp"), String::from("hb"), String::from("IE"), String::from("Al"), String::from("z0"), String::from("Bv"), String::from("Fi"), String::from("1G"), String::from("W8"), String::from("Sx"), String::from("E9"), String::from("rW"), String::from("fe"), String::from("mz"), String::from("6I"), String::from("bO"), String::from("ax"), String::from("t8"), String::from("Qx"), String::from("5K"), String::from("uf"), String::from("xc")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_388() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "M5.Z5.r1.8h.1V.D2.XD.jJ.Nj.XF.uf.X3.C5.xx.ty.nw.Sz.wl.md.tL.yY.Mv.15.eB.Ie",
         "M5.Z5.r1.8h.1V.D2.XD.jJ.Nj.XF.uf.X3.C5.xx.ty.nw.Sz.wl.md.tL.yY.Mv.15.eB.Ie.IU.Nz.j2.hr.ZC.p3.rl.fD.V8.RG.5e.04.9y.ry.2i.jF.1u.mg.3X.r3.mj.LJ.IL.E7.MW",
         vec![String::from("IU"), String::from("Nz"), String::from("j2"), String::from("hr"), String::from("ZC"), String::from("p3"), String::from("rl"), String::from("fD"), String::from("V8"), String::from("RG"), String::from("5e"), String::from("04"), String::from("9y"), String::from("ry"), String::from("2i"), String::from("jF"), String::from("1u"), String::from("mg"), String::from("3X"), String::from("r3"), String::from("mj"), String::from("LJ"), String::from("IL"), String::from("E7"), String::from("MW")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_389() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "1H.Xe.1b.nB.1D.ay.YM.x3.jK.Ic.PB.Ev.yP.XK.TE.Qg.92.nJ.UC.Ry.Ko.TU.Em.aV.x6.lD.aH.z2.MQ.Sl.5X.pA.Hx.xp.Ig.Qw.N6",
         "1H.Xe.1b.nB.1D.ay.YM.x3.jK.Ic.PB.Ev.yP.XK.TE.Qg.92.nJ.UC.Ry.Ko.TU.Em.aV.x6.lD.aH.z2.MQ.Sl.5X.pA.Hx.xp.Ig.Qw.N6.8W.vm.AR.yX.fk.dH.KA.iX.B1.cI.O9.da.T5",
         vec![String::from("8W"), String::from("vm"), String::from("AR"), String::from("yX"), String::from("fk"), String::from("dH"), String::from("KA"), String::from("iX"), String::from("B1"), String::from("cI"), String::from("O9"), String::from("da"), String::from("T5")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_390() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Mu.Et.0H.nF.VI.YH.t9.wc.b3.Sz.xl.ni.Ab.CZ.JW.T0.Er.3x.bU.I2.Va.n8.D7.Ks.3x.ID.7h.Qw.Xu.bE.g5.Wi.XT.D8.c4.ax.On.tB.cv.Me.BY.MX.DP.df.l3.wv.TK.0Z",
         "Mu.Et.0H.nF.VI.YH.t9.wc.b3.Sz.xl.ni.Ab.CZ.JW.T0.Er.3x.bU.I2.Va.n8.D7.Ks.3x.ID.7h.Qw.Xu.bE.g5.Wi.XT.D8.c4.ax.On.tB.cv.Me.BY.MX.DP.df.l3.wv.TK.0Z.ye.Gk",
         vec![String::from("ye"), String::from("Gk")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_391() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "DV.nU.SM.0W.iN.Uz.8m.ly.gT.sn.qA.p8.gb.ic.C2.bG.5W.tY.xy.1h.me.Rt.l3.bG.l4.cs.wv.UE.DR.3U.8a.gG.tC.HF.j7.4m.Cl.j3.pP.hS.fA.CC.0b.NG.Xd.Qe.LV.RH.VQ",
         "DV.nU.SM.0W.iN.Uz.8m.ly.gT.sn.qA.p8.gb.ic.C2.bG.5W.tY.xy.1h.me.Rt.l3.bG.l4.cs.wv.UE.DR.3U.8a.gG.tC.HF.j7.4m.Cl.j3.pP.hS.fA.CC.0b.NG.Xd.Qe.LV.RH.VQ.7I",
         vec![String::from("7I")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_392() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Be",
         "Be.ym.HE.ss.sK.h6.51.r4.Bd.R4.iD.Gp.Kz.Xh.9M.3D.Wl.JH.vK.53.Ww.mZ.Ci.m1.Z3.qE.Eo.dB.1C.wN.em.Xn.Gv.Rn.aQ.tq.q4.DG.OF.W4.dS.j3.T5.J7.VT.4e.m4.hV.zk.pX.Lp.f3.JH.OE.YY.lv.aM.e3.j6.Ix.xs.7L.L7.07.TG.Uf.wx.eB.Rj.xo.uA.xE.o3.BA.Fk.TI.rC.lw.9f.Bu.ar.lG.2W.ln.Ay.87.th.FR.w7.bL.zm.i4.gm.ES.ad.sT.As.wk.gt.Ep",
         vec![String::from("ym"), String::from("HE"), String::from("ss"), String::from("sK"), String::from("h6"), String::from("51"), String::from("r4"), String::from("Bd"), String::from("R4"), String::from("iD"), String::from("Gp"), String::from("Kz"), String::from("Xh"), String::from("9M"), String::from("3D"), String::from("Wl"), String::from("JH"), String::from("vK"), String::from("53"), String::from("Ww"), String::from("mZ"), String::from("Ci"), String::from("m1"), String::from("Z3"), String::from("qE"), String::from("Eo"), String::from("dB"), String::from("1C"), String::from("wN"), String::from("em"), String::from("Xn"), String::from("Gv"), String::from("Rn"), String::from("aQ"), String::from("tq"), String::from("q4"), String::from("DG"), String::from("OF"), String::from("W4"), String::from("dS"), String::from("j3"), String::from("T5"), String::from("J7"), String::from("VT"), String::from("4e"), String::from("m4"), String::from("hV"), String::from("zk"), String::from("pX"), String::from("Lp"), String::from("f3"), String::from("JH"), String::from("OE"), String::from("YY"), String::from("lv"), String::from("aM"), String::from("e3"), String::from("j6"), String::from("Ix"), String::from("xs"), String::from("7L"), String::from("L7"), String::from("07"), String::from("TG"), String::from("Uf"), String::from("wx"), String::from("eB"), String::from("Rj"), String::from("xo"), String::from("uA"), String::from("xE"), String::from("o3"), String::from("BA"), String::from("Fk"), String::from("TI"), String::from("rC"), String::from("lw"), String::from("9f"), String::from("Bu"), String::from("ar"), String::from("lG"), String::from("2W"), String::from("ln"), String::from("Ay"), String::from("87"), String::from("th"), String::from("FR"), String::from("w7"), String::from("bL"), String::from("zm"), String::from("i4"), String::from("gm"), String::from("ES"), String::from("ad"), String::from("sT"), String::from("As"), String::from("wk"), String::from("gt"), String::from("Ep")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_393() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "hk.aJ",
         "hk.aJ.68.yI.YN.Jy.WA.Z0.wl.ZR.QA.H0.pt.8W.lE.iG.gH.69.Tk.Vk.TN.j3.Mj.zw.90.Jw.PU.3b.PZ.JL.E0.9Q.SE.VA.ND.Ke.xa.bp.SM.jL.xO.sb.KV.AU.Se.3s.gk.v2.iY.dE.m3.80.LH.5t.hv.7V.XK.xm.CW.Ro.qW.U4.6e.NN.ur.Rx.Sz.xJ.PL.6I.zU.EA.25.69.rt.51.SK.Oa.1W.zx.mV.5A.o2.QS.fJ.Ss.CM.J2.gU.Mw.2P.Vn.b2.q6.1M.Eg.tT.Oc.dF.KL",
         vec![String::from("68"), String::from("yI"), String::from("YN"), String::from("Jy"), String::from("WA"), String::from("Z0"), String::from("wl"), String::from("ZR"), String::from("QA"), String::from("H0"), String::from("pt"), String::from("8W"), String::from("lE"), String::from("iG"), String::from("gH"), String::from("69"), String::from("Tk"), String::from("Vk"), String::from("TN"), String::from("j3"), String::from("Mj"), String::from("zw"), String::from("90"), String::from("Jw"), String::from("PU"), String::from("3b"), String::from("PZ"), String::from("JL"), String::from("E0"), String::from("9Q"), String::from("SE"), String::from("VA"), String::from("ND"), String::from("Ke"), String::from("xa"), String::from("bp"), String::from("SM"), String::from("jL"), String::from("xO"), String::from("sb"), String::from("KV"), String::from("AU"), String::from("Se"), String::from("3s"), String::from("gk"), String::from("v2"), String::from("iY"), String::from("dE"), String::from("m3"), String::from("80"), String::from("LH"), String::from("5t"), String::from("hv"), String::from("7V"), String::from("XK"), String::from("xm"), String::from("CW"), String::from("Ro"), String::from("qW"), String::from("U4"), String::from("6e"), String::from("NN"), String::from("ur"), String::from("Rx"), String::from("Sz"), String::from("xJ"), String::from("PL"), String::from("6I"), String::from("zU"), String::from("EA"), String::from("25"), String::from("69"), String::from("rt"), String::from("51"), String::from("SK"), String::from("Oa"), String::from("1W"), String::from("zx"), String::from("mV"), String::from("5A"), String::from("o2"), String::from("QS"), String::from("fJ"), String::from("Ss"), String::from("CM"), String::from("J2"), String::from("gU"), String::from("Mw"), String::from("2P"), String::from("Vn"), String::from("b2"), String::from("q6"), String::from("1M"), String::from("Eg"), String::from("tT"), String::from("Oc"), String::from("dF"), String::from("KL")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_394() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "LU.gu.8r.uT.WK.xJ.hk.CI.KW.86.CF.ea.xS.Qq.Oa.de.Dn.Az.Xf.cG.7T.Ga.aO.Ji.oj",
         "LU.gu.8r.uT.WK.xJ.hk.CI.KW.86.CF.ea.xS.Qq.Oa.de.Dn.Az.Xf.cG.7T.Ga.aO.Ji.oj.bP.ef.yB.HE.hD.Br.FN.dv.D8.sh.zh.gO.YN.Po.nF.pS.rq.Px.IM.pf.p1.KY.2Q.bX.hv.Ux.Zy.95.fx.YV.sp.41.12.fB.7o.WE.lJ.b8.ls.8Q.aa.RX.mb.ar.Zu.np.qU.rK.fz.Fe.Pi.K9.Ku.rp.1n.iA.Pe.bz.eD.o0.NR.Pa.68.jQ.jt.1W.Zi.ga.vS.zt.6x.Fs.Ya.kk.EH",
         vec![String::from("bP"), String::from("ef"), String::from("yB"), String::from("HE"), String::from("hD"), String::from("Br"), String::from("FN"), String::from("dv"), String::from("D8"), String::from("sh"), String::from("zh"), String::from("gO"), String::from("YN"), String::from("Po"), String::from("nF"), String::from("pS"), String::from("rq"), String::from("Px"), String::from("IM"), String::from("pf"), String::from("p1"), String::from("KY"), String::from("2Q"), String::from("bX"), String::from("hv"), String::from("Ux"), String::from("Zy"), String::from("95"), String::from("fx"), String::from("YV"), String::from("sp"), String::from("41"), String::from("12"), String::from("fB"), String::from("7o"), String::from("WE"), String::from("lJ"), String::from("b8"), String::from("ls"), String::from("8Q"), String::from("aa"), String::from("RX"), String::from("mb"), String::from("ar"), String::from("Zu"), String::from("np"), String::from("qU"), String::from("rK"), String::from("fz"), String::from("Fe"), String::from("Pi"), String::from("K9"), String::from("Ku"), String::from("rp"), String::from("1n"), String::from("iA"), String::from("Pe"), String::from("bz"), String::from("eD"), String::from("o0"), String::from("NR"), String::from("Pa"), String::from("68"), String::from("jQ"), String::from("jt"), String::from("1W"), String::from("Zi"), String::from("ga"), String::from("vS"), String::from("zt"), String::from("6x"), String::from("Fs"), String::from("Ya"), String::from("kk"), String::from("EH")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_395() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "iZ.01.Og.qk.Bi.bZ.59.YV.4t.Sy.VO.yk.dt.gn.C0.pC.wf.cx.lI.PG.bf.76.EL.kj.3W.x0.3T.8v.Wx.oS.2d.xf.Cs.pg.to.1a.J8.bu.km.vl.vA.mX.OG.am.Fv.WP.IK.5r.o6.pD",
         "iZ.01.Og.qk.Bi.bZ.59.YV.4t.Sy.VO.yk.dt.gn.C0.pC.wf.cx.lI.PG.bf.76.EL.kj.3W.x0.3T.8v.Wx.oS.2d.xf.Cs.pg.to.1a.J8.bu.km.vl.vA.mX.OG.am.Fv.WP.IK.5r.o6.pD.Kd.UC.1U.zF.Fe.Wm.su.aL.Qm.oY.zQ.3Q.KL.Gy.CB.Is.JZ.ex.zY.BI.kI.04.Of.fO.1v.G1.9L.QG.Ld.ke.DH.86.tH.Zc.KZ.av.ue.84.DE.09.qD.QO.51.w7.ZN.w9.oU.R8.ed.Kq",
         vec![String::from("Kd"), String::from("UC"), String::from("1U"), String::from("zF"), String::from("Fe"), String::from("Wm"), String::from("su"), String::from("aL"), String::from("Qm"), String::from("oY"), String::from("zQ"), String::from("3Q"), String::from("KL"), String::from("Gy"), String::from("CB"), String::from("Is"), String::from("JZ"), String::from("ex"), String::from("zY"), String::from("BI"), String::from("kI"), String::from("04"), String::from("Of"), String::from("fO"), String::from("1v"), String::from("G1"), String::from("9L"), String::from("QG"), String::from("Ld"), String::from("ke"), String::from("DH"), String::from("86"), String::from("tH"), String::from("Zc"), String::from("KZ"), String::from("av"), String::from("ue"), String::from("84"), String::from("DE"), String::from("09"), String::from("qD"), String::from("QO"), String::from("51"), String::from("w7"), String::from("ZN"), String::from("w9"), String::from("oU"), String::from("R8"), String::from("ed"), String::from("Kq")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_396() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "41.fh.j9.qE.Cp.XM.iC.Ll.AF.od.d2.WT.4x.Ok.s7.KO.XL.w1.aa.Eg.sa.Rs.mn.mM.rQ.E5.vw.B5.Ub.Y9.yq.rz.D7.Cf.FJ.CB.e8.3F.yP.8f.Yj.9B.9E.4N.SG.fm.xs.EP.4Q.eY.YN.QU.dc.db.mK.r0.09.EH.Tl.rM.SM.N4.Mj.pN.2E.tP.eJ.0S.Xy.bK.Xa.7c.QP.UV.pM",
         "41.fh.j9.qE.Cp.XM.iC.Ll.AF.od.d2.WT.4x.Ok.s7.KO.XL.w1.aa.Eg.sa.Rs.mn.mM.rQ.E5.vw.B5.Ub.Y9.yq.rz.D7.Cf.FJ.CB.e8.3F.yP.8f.Yj.9B.9E.4N.SG.fm.xs.EP.4Q.eY.YN.QU.dc.db.mK.r0.09.EH.Tl.rM.SM.N4.Mj.pN.2E.tP.eJ.0S.Xy.bK.Xa.7c.QP.UV.pM.u2.Qr.WK.YO.bc.Hl.wN.xR.69.NY.4L.ZM.jZ.0W.Gt.Qy.T1.uH.4i.zw.YC.vO.aQ.zz.hb",
         vec![String::from("u2"), String::from("Qr"), String::from("WK"), String::from("YO"), String::from("bc"), String::from("Hl"), String::from("wN"), String::from("xR"), String::from("69"), String::from("NY"), String::from("4L"), String::from("ZM"), String::from("jZ"), String::from("0W"), String::from("Gt"), String::from("Qy"), String::from("T1"), String::from("uH"), String::from("4i"), String::from("zw"), String::from("YC"), String::from("vO"), String::from("aQ"), String::from("zz"), String::from("hb")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_397() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Jb.fM.Iw.XE.Tb.oV.MY.TE.1J.HD.Iv.fP.ZT.PL.Fd.Yr.SK.Ri.lw.UE.f1.Tk.94.9q.w9.CM.t6.ij.Sw.0f.fx.HH.nE.O8.lC.OP.ZC.uv.Ow.WC.sK.AP.hz.Xd.eB.WX.RG.UD.Sg.Tv.dH.Tr.Be.X6.kh.iu.mX.Od.cg.9V.Pk.3P.Lt.xG.NV.IX.TY.o4.Zj.Ji.pa.1x.yj.NC.87.Pg.ub.CJ.QD.wC.e8.02.j3.NK.0L.p3.vr.e0.Rk.SN.bU.5S.Xd.pn.Mi.aG.0P.ni",
         "Jb.fM.Iw.XE.Tb.oV.MY.TE.1J.HD.Iv.fP.ZT.PL.Fd.Yr.SK.Ri.lw.UE.f1.Tk.94.9q.w9.CM.t6.ij.Sw.0f.fx.HH.nE.O8.lC.OP.ZC.uv.Ow.WC.sK.AP.hz.Xd.eB.WX.RG.UD.Sg.Tv.dH.Tr.Be.X6.kh.iu.mX.Od.cg.9V.Pk.3P.Lt.xG.NV.IX.TY.o4.Zj.Ji.pa.1x.yj.NC.87.Pg.ub.CJ.QD.wC.e8.02.j3.NK.0L.p3.vr.e0.Rk.SN.bU.5S.Xd.pn.Mi.aG.0P.ni.Hb.9m",
         vec![String::from("Hb"), String::from("9m")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_398() {
    let k = 2;
    let gamma = 4;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "YN.xV.y0.2n.6g.s4.QC.ic.Ph.1x.kb.aI.4K.2L.ta.Me.yl.JY.Jk.xg.SX.AI.Wb.lr.E8.ct.xz.hb.2Q.kl.BA.d8.G6.tr.nr.yb.kF.rp.By.HB.rv.8e.Tf.RP.7M.9w.w1.Rp.Cs.cY.pB.vM.0k.Vg.h4.Kt.Bo.E2.p3.s3.kF.Hh.HB.Va.02.n1.Ga.pp.Qy.Vu.Y3.QR.xP.IY.H3.sY.kA.h2.gP.53.gJ.OY.dz.VK.Wn.qm.eK.Fi.IP.ty.qd.iD.3Y.ft.rV.dW.dm.Rz.tq",
         "YN.xV.y0.2n.6g.s4.QC.ic.Ph.1x.kb.aI.4K.2L.ta.Me.yl.JY.Jk.xg.SX.AI.Wb.lr.E8.ct.xz.hb.2Q.kl.BA.d8.G6.tr.nr.yb.kF.rp.By.HB.rv.8e.Tf.RP.7M.9w.w1.Rp.Cs.cY.pB.vM.0k.Vg.h4.Kt.Bo.E2.p3.s3.kF.Hh.HB.Va.02.n1.Ga.pp.Qy.Vu.Y3.QR.xP.IY.H3.sY.kA.h2.gP.53.gJ.OY.dz.VK.Wn.qm.eK.Fi.IP.ty.qd.iD.3Y.ft.rV.dW.dm.Rz.tq.fC",
         vec![String::from("fC")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_399() {
    let k = 2;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "6G",
         "6G.4R",
         vec![String::from("4R")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_400() {
    let k = 2;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Tj",
         "Tj.Qw.Eq.xS.Ak",
         vec![String::from("Qw"), String::from("Eq"), String::from("xS"), String::from("Ak")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_401() {
    let k = 2;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "S0.kx",
         "S0.kx.KN.d2.6i",
         vec![String::from("KN"), String::from("d2"), String::from("6i")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_402() {
    let k = 2;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "He.1d.rG",
         "He.1d.rG.j2.cu",
         vec![String::from("j2"), String::from("cu")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_403() {
    let k = 2;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "sc.5F.Nw.En",
         "sc.5F.Nw.En.uD",
         vec![String::from("uD")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_404() {
    let k = 2;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "eE",
         "eE.gG.Eb.DO.nF.Ew.Zc.Qk.bw.2V",
         vec![String::from("gG"), String::from("Eb"), String::from("DO"), String::from("nF"), String::from("Ew"), String::from("Zc"), String::from("Qk"), String::from("bw"), String::from("2V")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_405() {
    let k = 2;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "RY.Zm",
         "RY.Zm.T1.h0.bM.bn.59.n0.YB.Jz",
         vec![String::from("T1"), String::from("h0"), String::from("bM"), String::from("bn"), String::from("59"), String::from("n0"), String::from("YB"), String::from("Jz")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_406() {
    let k = 2;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "zi.8d.Wx.XU.tf",
         "zi.8d.Wx.XU.tf.mQ.hJ.si.ZS.RE",
         vec![String::from("mQ"), String::from("hJ"), String::from("si"), String::from("ZS"), String::from("RE")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_407() {
    let k = 2;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "ee.VK.LV.zW.oX.6h.bD",
         "ee.VK.LV.zW.oX.6h.bD.7S.7E.t2",
         vec![String::from("7S"), String::from("7E"), String::from("t2")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_408() {
    let k = 2;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "GO.Ar.0C.0Y.1A.uG.vE.yZ",
         "GO.Ar.0C.0Y.1A.uG.vE.yZ.lD.k5",
         vec![String::from("lD"), String::from("k5")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_409() {
    let k = 2;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "VX.md.n1.Hy.0y.yR.XK.xo.QS",
         "VX.md.n1.Hy.0y.yR.XK.xo.QS.Ro",
         vec![String::from("Ro")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_410() {
    let k = 2;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Af",
         "Af.WF.ON.4x.6v.1L.b2.VR.YC.uQ.zx.il.Nm.II.KG.0f.In.Ju.fE.Za.W2.rJ.cN.OT.QE.J2.0S.SP.CP.dU.UU.P5.gi.lt.wN.z8.MD.Lp.dD.XR.h4.Bh.iY.1S.sd.7D.qL.BV.54.nW",
         vec![String::from("WF"), String::from("ON"), String::from("4x"), String::from("6v"), String::from("1L"), String::from("b2"), String::from("VR"), String::from("YC"), String::from("uQ"), String::from("zx"), String::from("il"), String::from("Nm"), String::from("II"), String::from("KG"), String::from("0f"), String::from("In"), String::from("Ju"), String::from("fE"), String::from("Za"), String::from("W2"), String::from("rJ"), String::from("cN"), String::from("OT"), String::from("QE"), String::from("J2"), String::from("0S"), String::from("SP"), String::from("CP"), String::from("dU"), String::from("UU"), String::from("P5"), String::from("gi"), String::from("lt"), String::from("wN"), String::from("z8"), String::from("MD"), String::from("Lp"), String::from("dD"), String::from("XR"), String::from("h4"), String::from("Bh"), String::from("iY"), String::from("1S"), String::from("sd"), String::from("7D"), String::from("qL"), String::from("BV"), String::from("54"), String::from("nW")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_411() {
    let k = 2;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "qH.1w",
         "qH.1w.01.OJ.TB.Rd.ND.0v.Pn.59.ha.Hy.TX.st.Fr.Go.sW.HE.FF.eG.r9.dS.Ib.Es.D8.Mh.ZM.rv.5B.m1.qI.Yh.Ys.rD.VB.5s.nd.ga.dh.jb.j8.Vc.YN.bg.Qe.fr.mM.BN.8k.2S",
         vec![String::from("01"), String::from("OJ"), String::from("TB"), String::from("Rd"), String::from("ND"), String::from("0v"), String::from("Pn"), String::from("59"), String::from("ha"), String::from("Hy"), String::from("TX"), String::from("st"), String::from("Fr"), String::from("Go"), String::from("sW"), String::from("HE"), String::from("FF"), String::from("eG"), String::from("r9"), String::from("dS"), String::from("Ib"), String::from("Es"), String::from("D8"), String::from("Mh"), String::from("ZM"), String::from("rv"), String::from("5B"), String::from("m1"), String::from("qI"), String::from("Yh"), String::from("Ys"), String::from("rD"), String::from("VB"), String::from("5s"), String::from("nd"), String::from("ga"), String::from("dh"), String::from("jb"), String::from("j8"), String::from("Vc"), String::from("YN"), String::from("bg"), String::from("Qe"), String::from("fr"), String::from("mM"), String::from("BN"), String::from("8k"), String::from("2S")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_412() {
    let k = 2;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Fe.WR.mV.ef.DP.PU.YC.rl.8L.Zp.VZ.QQ",
         "Fe.WR.mV.ef.DP.PU.YC.rl.8L.Zp.VZ.QQ.lq.Fz.9z.LR.8T.lx.r7.jJ.s6.2E.sn.sE.UG.Jo.nh.1X.kq.kh.e0.eR.cm.mB.jr.YH.fB.66.7z.wc.sI.GU.a8.nJ.zX.hQ.GW.Hy.cE.Z3",
         vec![String::from("lq"), String::from("Fz"), String::from("9z"), String::from("LR"), String::from("8T"), String::from("lx"), String::from("r7"), String::from("jJ"), String::from("s6"), String::from("2E"), String::from("sn"), String::from("sE"), String::from("UG"), String::from("Jo"), String::from("nh"), String::from("1X"), String::from("kq"), String::from("kh"), String::from("e0"), String::from("eR"), String::from("cm"), String::from("mB"), String::from("jr"), String::from("YH"), String::from("fB"), String::from("66"), String::from("7z"), String::from("wc"), String::from("sI"), String::from("GU"), String::from("a8"), String::from("nJ"), String::from("zX"), String::from("hQ"), String::from("GW"), String::from("Hy"), String::from("cE"), String::from("Z3")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_413() {
    let k = 2;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "vt.01.Xz.za.37.Xt.o9.Lh.H0.8P.55.1d.ik.AX.nb.g8.V2.so.OY.YF.4P.q2.bP.AI.wp",
         "vt.01.Xz.za.37.Xt.o9.Lh.H0.8P.55.1d.ik.AX.nb.g8.V2.so.OY.YF.4P.q2.bP.AI.wp.Kf.gW.Qp.st.CV.fM.Ia.sI.KH.2B.x6.Xm.8O.OL.PP.6J.SL.OI.0F.WP.PA.4b.Df.XB.aP",
         vec![String::from("Kf"), String::from("gW"), String::from("Qp"), String::from("st"), String::from("CV"), String::from("fM"), String::from("Ia"), String::from("sI"), String::from("KH"), String::from("2B"), String::from("x6"), String::from("Xm"), String::from("8O"), String::from("OL"), String::from("PP"), String::from("6J"), String::from("SL"), String::from("OI"), String::from("0F"), String::from("WP"), String::from("PA"), String::from("4b"), String::from("Df"), String::from("XB"), String::from("aP")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_414() {
    let k = 2;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Jv.py.wV.X7.Jo.Zl.2j.vz.jZ.Cd.IC.4a.SM.eO.zv.Me.de.Qj.oQ.Tw.5k.ZX.mO.fq.W1.44.Rq.sh.fG.tx.6x.Pj.9o.V8.M3.2y.rS",
         "Jv.py.wV.X7.Jo.Zl.2j.vz.jZ.Cd.IC.4a.SM.eO.zv.Me.de.Qj.oQ.Tw.5k.ZX.mO.fq.W1.44.Rq.sh.fG.tx.6x.Pj.9o.V8.M3.2y.rS.BZ.Uq.36.P4.Tf.6e.KH.Pq.qU.eP.hp.Hc.ee",
         vec![String::from("BZ"), String::from("Uq"), String::from("36"), String::from("P4"), String::from("Tf"), String::from("6e"), String::from("KH"), String::from("Pq"), String::from("qU"), String::from("eP"), String::from("hp"), String::from("Hc"), String::from("ee")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_415() {
    let k = 2;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "1D.EO.mb.Th.sQ.Mt.gj.4H.k2.SR.1B.kO.sl.YN.xy.I4.oP.j2.AM.tz.RH.K4.d9.UH.co.SE.mi.6C.4C.EZ.gQ.oC.Hf.vU.wx.Lo.85.Tn.ss.cj.Ib.5n.IM.tT.pS.06.sH.K6",
         "1D.EO.mb.Th.sQ.Mt.gj.4H.k2.SR.1B.kO.sl.YN.xy.I4.oP.j2.AM.tz.RH.K4.d9.UH.co.SE.mi.6C.4C.EZ.gQ.oC.Hf.vU.wx.Lo.85.Tn.ss.cj.Ib.5n.IM.tT.pS.06.sH.K6.Ez.Wd",
         vec![String::from("Ez"), String::from("Wd")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_416() {
    let k = 2;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "AE.KY.gH.AB.07.Lu.sT.gH.PC.5r.Xs.mX.vV.cA.mC.oM.rc.W0.G1.aZ.vZ.Le.np.vA.62.eH.m0.Ye.R1.wB.gY.Ev.Eh.uq.o3.BG.Ot.1T.8F.oa.tp.8L.Sh.9B.4a.bb.dd.Eq.XF",
         "AE.KY.gH.AB.07.Lu.sT.gH.PC.5r.Xs.mX.vV.cA.mC.oM.rc.W0.G1.aZ.vZ.Le.np.vA.62.eH.m0.Ye.R1.wB.gY.Ev.Eh.uq.o3.BG.Ot.1T.8F.oa.tp.8L.Sh.9B.4a.bb.dd.Eq.XF.QM",
         vec![String::from("QM")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_417() {
    let k = 2;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Vm",
         "Vm.8R.Cz.Nm.WU.h4.hP.7D.bu.nJ.E1.rB.ec.FQ.OT.FE.nu.iR.1i.G5.9Q.Q2.Fd.oE.E3.43.Fv.BH.gp.5P.P0.WF.Pg.xw.Wq.RL.lh.DK.q5.zz.14.Lw.66.YZ.ng.M8.8i.YD.tK.pJ.Lq.P9.2s.vn.ff.RE.IP.Xe.sb.3e.RF.TZ.6V.kj.y6.yj.jI.8y.WB.G2.2f.TN.0j.0b.EB.WU.mM.2d.Dz.on.bh.It.IF.ky.LF.0d.Rd.y2.iZ.z7.fM.po.HK.bv.PZ.hJ.hE.un.n7.iU",
         vec![String::from("8R"), String::from("Cz"), String::from("Nm"), String::from("WU"), String::from("h4"), String::from("hP"), String::from("7D"), String::from("bu"), String::from("nJ"), String::from("E1"), String::from("rB"), String::from("ec"), String::from("FQ"), String::from("OT"), String::from("FE"), String::from("nu"), String::from("iR"), String::from("1i"), String::from("G5"), String::from("9Q"), String::from("Q2"), String::from("Fd"), String::from("oE"), String::from("E3"), String::from("43"), String::from("Fv"), String::from("BH"), String::from("gp"), String::from("5P"), String::from("P0"), String::from("WF"), String::from("Pg"), String::from("xw"), String::from("Wq"), String::from("RL"), String::from("lh"), String::from("DK"), String::from("q5"), String::from("zz"), String::from("14"), String::from("Lw"), String::from("66"), String::from("YZ"), String::from("ng"), String::from("M8"), String::from("8i"), String::from("YD"), String::from("tK"), String::from("pJ"), String::from("Lq"), String::from("P9"), String::from("2s"), String::from("vn"), String::from("ff"), String::from("RE"), String::from("IP"), String::from("Xe"), String::from("sb"), String::from("3e"), String::from("RF"), String::from("TZ"), String::from("6V"), String::from("kj"), String::from("y6"), String::from("yj"), String::from("jI"), String::from("8y"), String::from("WB"), String::from("G2"), String::from("2f"), String::from("TN"), String::from("0j"), String::from("0b"), String::from("EB"), String::from("WU"), String::from("mM"), String::from("2d"), String::from("Dz"), String::from("on"), String::from("bh"), String::from("It"), String::from("IF"), String::from("ky"), String::from("LF"), String::from("0d"), String::from("Rd"), String::from("y2"), String::from("iZ"), String::from("z7"), String::from("fM"), String::from("po"), String::from("HK"), String::from("bv"), String::from("PZ"), String::from("hJ"), String::from("hE"), String::from("un"), String::from("n7"), String::from("iU")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_418() {
    let k = 2;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "1O.s8",
         "1O.s8.y5.GU.64.Nk.8b.8V.gi.pl.LK.Z1.gY.W7.f7.1l.bj.x1.Az.5X.3X.QB.8C.Hf.0z.af.Xr.e4.xp.6G.Jd.TP.YH.LK.3p.Lr.CS.Zk.qT.TU.oi.cz.uS.qc.DI.Wz.Yh.YZ.po.e9.3S.kQ.zY.2K.vT.6D.Ec.hC.Bz.Qz.8L.Wc.oJ.52.GN.ub.NE.11.P0.Ky.k1.oF.Qu.yA.9r.W6.ck.Vz.Pk.gy.Il.Qt.aM.Bf.Es.Hb.z6.mX.3M.eo.EP.rr.nL.CJ.4n.JS.d2.gf.Ul.ZS",
         vec![String::from("y5"), String::from("GU"), String::from("64"), String::from("Nk"), String::from("8b"), String::from("8V"), String::from("gi"), String::from("pl"), String::from("LK"), String::from("Z1"), String::from("gY"), String::from("W7"), String::from("f7"), String::from("1l"), String::from("bj"), String::from("x1"), String::from("Az"), String::from("5X"), String::from("3X"), String::from("QB"), String::from("8C"), String::from("Hf"), String::from("0z"), String::from("af"), String::from("Xr"), String::from("e4"), String::from("xp"), String::from("6G"), String::from("Jd"), String::from("TP"), String::from("YH"), String::from("LK"), String::from("3p"), String::from("Lr"), String::from("CS"), String::from("Zk"), String::from("qT"), String::from("TU"), String::from("oi"), String::from("cz"), String::from("uS"), String::from("qc"), String::from("DI"), String::from("Wz"), String::from("Yh"), String::from("YZ"), String::from("po"), String::from("e9"), String::from("3S"), String::from("kQ"), String::from("zY"), String::from("2K"), String::from("vT"), String::from("6D"), String::from("Ec"), String::from("hC"), String::from("Bz"), String::from("Qz"), String::from("8L"), String::from("Wc"), String::from("oJ"), String::from("52"), String::from("GN"), String::from("ub"), String::from("NE"), String::from("11"), String::from("P0"), String::from("Ky"), String::from("k1"), String::from("oF"), String::from("Qu"), String::from("yA"), String::from("9r"), String::from("W6"), String::from("ck"), String::from("Vz"), String::from("Pk"), String::from("gy"), String::from("Il"), String::from("Qt"), String::from("aM"), String::from("Bf"), String::from("Es"), String::from("Hb"), String::from("z6"), String::from("mX"), String::from("3M"), String::from("eo"), String::from("EP"), String::from("rr"), String::from("nL"), String::from("CJ"), String::from("4n"), String::from("JS"), String::from("d2"), String::from("gf"), String::from("Ul"), String::from("ZS")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_419() {
    let k = 2;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "ct.TA.x1.gd.VM.jp.Fc.kv.Rt.VR.8Z.eC.XB.7W.jK.9d.un.2D.09.6x.t7.GF.6j.b4.Qj",
         "ct.TA.x1.gd.VM.jp.Fc.kv.Rt.VR.8Z.eC.XB.7W.jK.9d.un.2D.09.6x.t7.GF.6j.b4.Qj.st.jH.JM.0T.Qj.RE.9h.fp.0w.hR.DE.Et.Zy.cX.gX.r6.8B.qT.Vu.Ov.yf.wk.yC.Lp.Pn.8A.uK.Zy.xO.tb.Ls.42.c7.Bv.Ok.GQ.qs.na.2E.7z.38.ac.7N.BD.Mt.A9.44.u8.gl.tI.xR.60.uS.ze.zJ.g7.za.Vc.MT.mN.hs.6k.Rk.3q.nb.Hl.sb.wY.HH.5z.US.Rb.UJ.KM.hK",
         vec![String::from("st"), String::from("jH"), String::from("JM"), String::from("0T"), String::from("Qj"), String::from("RE"), String::from("9h"), String::from("fp"), String::from("0w"), String::from("hR"), String::from("DE"), String::from("Et"), String::from("Zy"), String::from("cX"), String::from("gX"), String::from("r6"), String::from("8B"), String::from("qT"), String::from("Vu"), String::from("Ov"), String::from("yf"), String::from("wk"), String::from("yC"), String::from("Lp"), String::from("Pn"), String::from("8A"), String::from("uK"), String::from("Zy"), String::from("xO"), String::from("tb"), String::from("Ls"), String::from("42"), String::from("c7"), String::from("Bv"), String::from("Ok"), String::from("GQ"), String::from("qs"), String::from("na"), String::from("2E"), String::from("7z"), String::from("38"), String::from("ac"), String::from("7N"), String::from("BD"), String::from("Mt"), String::from("A9"), String::from("44"), String::from("u8"), String::from("gl"), String::from("tI"), String::from("xR"), String::from("60"), String::from("uS"), String::from("ze"), String::from("zJ"), String::from("g7"), String::from("za"), String::from("Vc"), String::from("MT"), String::from("mN"), String::from("hs"), String::from("6k"), String::from("Rk"), String::from("3q"), String::from("nb"), String::from("Hl"), String::from("sb"), String::from("wY"), String::from("HH"), String::from("5z"), String::from("US"), String::from("Rb"), String::from("UJ"), String::from("KM"), String::from("hK")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_420() {
    let k = 2;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "MO.go.Mt.p1.vV.MA.io.CL.Di.kc.Ts.LG.df.et.OW.QH.15.J2.wV.Dn.eq.VG.6D.Lk.54.pj.Kl.zV.Iz.My.NM.3V.6o.r2.qI.rn.fb.h8.Nj.vA.3u.CH.z4.q4.Pn.ZR.ze.qS.kX.Oe",
         "MO.go.Mt.p1.vV.MA.io.CL.Di.kc.Ts.LG.df.et.OW.QH.15.J2.wV.Dn.eq.VG.6D.Lk.54.pj.Kl.zV.Iz.My.NM.3V.6o.r2.qI.rn.fb.h8.Nj.vA.3u.CH.z4.q4.Pn.ZR.ze.qS.kX.Oe.VP.s3.wG.CS.Qi.iX.9Z.EG.E1.gZ.HB.sS.A1.GL.U0.ry.ZU.zE.xl.C4.xx.e9.4o.Rb.ma.x0.ZI.Ut.qB.lC.xD.th.Mm.oE.4g.b0.gt.KR.kb.vM.WH.gD.Jr.9B.Ln.cF.Rs.vh.3D.zJ",
         vec![String::from("VP"), String::from("s3"), String::from("wG"), String::from("CS"), String::from("Qi"), String::from("iX"), String::from("9Z"), String::from("EG"), String::from("E1"), String::from("gZ"), String::from("HB"), String::from("sS"), String::from("A1"), String::from("GL"), String::from("U0"), String::from("ry"), String::from("ZU"), String::from("zE"), String::from("xl"), String::from("C4"), String::from("xx"), String::from("e9"), String::from("4o"), String::from("Rb"), String::from("ma"), String::from("x0"), String::from("ZI"), String::from("Ut"), String::from("qB"), String::from("lC"), String::from("xD"), String::from("th"), String::from("Mm"), String::from("oE"), String::from("4g"), String::from("b0"), String::from("gt"), String::from("KR"), String::from("kb"), String::from("vM"), String::from("WH"), String::from("gD"), String::from("Jr"), String::from("9B"), String::from("Ln"), String::from("cF"), String::from("Rs"), String::from("vh"), String::from("3D"), String::from("zJ")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_421() {
    let k = 2;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "MN.c0.nj.12.iu.FZ.a7.qN.FD.jj.s2.Aq.Lf.FC.bi.k2.Wl.dQ.Iy.P1.uj.fL.0J.zY.jP.ZC.QG.XM.dB.vd.z8.EI.Ng.ee.J5.Kl.l2.7O.fy.D4.bu.03.Mf.Ur.qk.HI.GV.Gy.2w.qD.nh.pY.wy.NG.pm.Rn.Ma.hf.oA.xU.CX.vi.zo.gn.tc.XQ.Of.T7.XR.uj.5x.TT.jO.wx.58",
         "MN.c0.nj.12.iu.FZ.a7.qN.FD.jj.s2.Aq.Lf.FC.bi.k2.Wl.dQ.Iy.P1.uj.fL.0J.zY.jP.ZC.QG.XM.dB.vd.z8.EI.Ng.ee.J5.Kl.l2.7O.fy.D4.bu.03.Mf.Ur.qk.HI.GV.Gy.2w.qD.nh.pY.wy.NG.pm.Rn.Ma.hf.oA.xU.CX.vi.zo.gn.tc.XQ.Of.T7.XR.uj.5x.TT.jO.wx.58.y0.HA.rD.cA.KT.ar.vE.dr.rj.vr.pR.6C.sR.Qq.kT.CS.Qy.94.Bm.Fb.69.Zj.NL.SB.xR",
         vec![String::from("y0"), String::from("HA"), String::from("rD"), String::from("cA"), String::from("KT"), String::from("ar"), String::from("vE"), String::from("dr"), String::from("rj"), String::from("vr"), String::from("pR"), String::from("6C"), String::from("sR"), String::from("Qq"), String::from("kT"), String::from("CS"), String::from("Qy"), String::from("94"), String::from("Bm"), String::from("Fb"), String::from("69"), String::from("Zj"), String::from("NL"), String::from("SB"), String::from("xR")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_422() {
    let k = 2;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Rs.Iu.VW.rK.Uo.my.n8.RL.3T.Bt.gn.6G.xn.O9.bo.EZ.e6.kG.fQ.qL.YQ.DF.z9.8v.jK.JK.js.KK.sk.9H.O2.RP.om.Vv.wQ.lU.5z.6m.jo.U0.QL.r4.hW.hZ.hX.GT.pY.Kw.XV.Z4.tr.j3.MS.io.cc.FH.9H.xo.gi.FG.Ap.sF.r1.jo.6I.E0.0W.Ba.IS.Hq.Tc.Lk.7B.oz.RI.6h.xK.Xp.iI.Ng.Jh.Ha.nz.PW.DK.gA.5F.kb.WQ.5H.Be.k2.s2.yv.tF.Bm.kU.Uh",
         "Rs.Iu.VW.rK.Uo.my.n8.RL.3T.Bt.gn.6G.xn.O9.bo.EZ.e6.kG.fQ.qL.YQ.DF.z9.8v.jK.JK.js.KK.sk.9H.O2.RP.om.Vv.wQ.lU.5z.6m.jo.U0.QL.r4.hW.hZ.hX.GT.pY.Kw.XV.Z4.tr.j3.MS.io.cc.FH.9H.xo.gi.FG.Ap.sF.r1.jo.6I.E0.0W.Ba.IS.Hq.Tc.Lk.7B.oz.RI.6h.xK.Xp.iI.Ng.Jh.Ha.nz.PW.DK.gA.5F.kb.WQ.5H.Be.k2.s2.yv.tF.Bm.kU.Uh.JF.RH",
         vec![String::from("JF"), String::from("RH")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_423() {
    let k = 2;
    let gamma = 128;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "YD.QE.2z.pt.nk.LN.fY.FG.T1.nP.vr.Ew.VT.Hh.no.Kp.fz.tG.SS.8V.Gx.Xa.g6.Ta.n7.LV.o1.8S.Uh.7B.LB.Nd.nY.FK.R2.Ul.tP.NY.Pp.mg.HB.dN.5i.no.qW.LB.r7.vY.Dg.4h.ZL.Vv.y4.Ew.vC.TK.rD.ah.XC.h3.MN.oh.UN.0S.GB.Hk.7e.SW.tP.Ui.5b.Zx.SZ.ZO.tX.gw.wN.Ix.v9.tA.WG.SQ.tw.qR.ap.7P.vP.kL.0F.hR.xo.ZV.Bl.2Z.qA.A8.Tf.az.eU",
         "YD.QE.2z.pt.nk.LN.fY.FG.T1.nP.vr.Ew.VT.Hh.no.Kp.fz.tG.SS.8V.Gx.Xa.g6.Ta.n7.LV.o1.8S.Uh.7B.LB.Nd.nY.FK.R2.Ul.tP.NY.Pp.mg.HB.dN.5i.no.qW.LB.r7.vY.Dg.4h.ZL.Vv.y4.Ew.vC.TK.rD.ah.XC.h3.MN.oh.UN.0S.GB.Hk.7e.SW.tP.Ui.5b.Zx.SZ.ZO.tX.gw.wN.Ix.v9.tA.WG.SQ.tw.qR.ap.7P.vP.kL.0F.hR.xo.ZV.Bl.2Z.qA.A8.Tf.az.eU.kX",
         vec![String::from("kX")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_424() {
    let k = 2;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "sN",
         "sN.pM",
         vec![String::from("pM")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_425() {
    let k = 2;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Ee",
         "Ee.wa.aR.bI.WZ",
         vec![String::from("wa"), String::from("aR"), String::from("bI"), String::from("WZ")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_426() {
    let k = 2;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "re.qf",
         "re.qf.Wx.0j.lG",
         vec![String::from("Wx"), String::from("0j"), String::from("lG")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_427() {
    let k = 2;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "rf.XN.Wn",
         "rf.XN.Wn.j8.pE",
         vec![String::from("j8"), String::from("pE")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_428() {
    let k = 2;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "0g.UN.6d.11",
         "0g.UN.6d.11.VW",
         vec![String::from("VW")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_429() {
    let k = 2;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Vk",
         "Vk.eE.Ps.0q.Zc.FE.T0.ka.O8.ZA",
         vec![String::from("eE"), String::from("Ps"), String::from("0q"), String::from("Zc"), String::from("FE"), String::from("T0"), String::from("ka"), String::from("O8"), String::from("ZA")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_430() {
    let k = 2;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Gm.D2",
         "Gm.D2.7G.wk.EO.J1.ym.EJ.NE.2t",
         vec![String::from("7G"), String::from("wk"), String::from("EO"), String::from("J1"), String::from("ym"), String::from("EJ"), String::from("NE"), String::from("2t")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_431() {
    let k = 2;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Ke.tq.8s.4z.ew",
         "Ke.tq.8s.4z.ew.Ri.p9.Ol.jJ.aU",
         vec![String::from("Ri"), String::from("p9"), String::from("Ol"), String::from("jJ"), String::from("aU")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_432() {
    let k = 2;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Rp.WZ.wS.KO.DZ.aA.3l",
         "Rp.WZ.wS.KO.DZ.aA.3l.5H.sg.Xt",
         vec![String::from("5H"), String::from("sg"), String::from("Xt")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_433() {
    let k = 2;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "He.GG.Rv.4q.al.Wz.CT.hu",
         "He.GG.Rv.4q.al.Wz.CT.hu.SL.S4",
         vec![String::from("SL"), String::from("S4")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_434() {
    let k = 2;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "68.zq.cg.O6.gc.Z4.G2.Yx.2i",
         "68.zq.cg.O6.gc.Z4.G2.Yx.2i.S8",
         vec![String::from("S8")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_435() {
    let k = 2;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "lx",
         "lx.jJ.sw.KU.Po.LY.5m.qP.Dy.mu.WH.6C.vS.VM.xn.KA.tg.yl.Mg.Ue.Gt.Dx.Zi.Qi.1M.Vn.xP.gz.jL.kf.q5.8F.fI.sY.Zy.4e.8E.44.2q.FY.cF.Tk.z5.Zv.Ep.Ms.w8.SW.Wr.MK",
         vec![String::from("jJ"), String::from("sw"), String::from("KU"), String::from("Po"), String::from("LY"), String::from("5m"), String::from("qP"), String::from("Dy"), String::from("mu"), String::from("WH"), String::from("6C"), String::from("vS"), String::from("VM"), String::from("xn"), String::from("KA"), String::from("tg"), String::from("yl"), String::from("Mg"), String::from("Ue"), String::from("Gt"), String::from("Dx"), String::from("Zi"), String::from("Qi"), String::from("1M"), String::from("Vn"), String::from("xP"), String::from("gz"), String::from("jL"), String::from("kf"), String::from("q5"), String::from("8F"), String::from("fI"), String::from("sY"), String::from("Zy"), String::from("4e"), String::from("8E"), String::from("44"), String::from("2q"), String::from("FY"), String::from("cF"), String::from("Tk"), String::from("z5"), String::from("Zv"), String::from("Ep"), String::from("Ms"), String::from("w8"), String::from("SW"), String::from("Wr"), String::from("MK")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_436() {
    let k = 2;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "aW.CI",
         "aW.CI.ZD.MY.ID.jI.iw.su.9s.RV.Uy.Ko.DZ.vU.OK.gU.it.0N.uu.N0.tt.XS.vj.gj.Ce.8M.a5.zn.TD.Jz.Cc.p0.lq.Pp.Yf.Bu.3q.eF.Jr.ei.LE.Qv.q5.Fm.PA.d3.qx.1Q.UM.0p",
         vec![String::from("ZD"), String::from("MY"), String::from("ID"), String::from("jI"), String::from("iw"), String::from("su"), String::from("9s"), String::from("RV"), String::from("Uy"), String::from("Ko"), String::from("DZ"), String::from("vU"), String::from("OK"), String::from("gU"), String::from("it"), String::from("0N"), String::from("uu"), String::from("N0"), String::from("tt"), String::from("XS"), String::from("vj"), String::from("gj"), String::from("Ce"), String::from("8M"), String::from("a5"), String::from("zn"), String::from("TD"), String::from("Jz"), String::from("Cc"), String::from("p0"), String::from("lq"), String::from("Pp"), String::from("Yf"), String::from("Bu"), String::from("3q"), String::from("eF"), String::from("Jr"), String::from("ei"), String::from("LE"), String::from("Qv"), String::from("q5"), String::from("Fm"), String::from("PA"), String::from("d3"), String::from("qx"), String::from("1Q"), String::from("UM"), String::from("0p")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_437() {
    let k = 2;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "px.lT.tO.uc.BM.ZF.Ib.e4.OM.OZ.7c.n9",
         "px.lT.tO.uc.BM.ZF.Ib.e4.OM.OZ.7c.n9.ri.9s.4s.MD.0h.xH.eI.T6.zX.AM.nh.oN.vr.ce.r8.Ot.WX.dB.62.21.ik.By.EV.Tg.cV.01.cn.1d.lN.SZ.SW.WJ.Mt.Wm.Jq.o0.Rs.jv",
         vec![String::from("ri"), String::from("9s"), String::from("4s"), String::from("MD"), String::from("0h"), String::from("xH"), String::from("eI"), String::from("T6"), String::from("zX"), String::from("AM"), String::from("nh"), String::from("oN"), String::from("vr"), String::from("ce"), String::from("r8"), String::from("Ot"), String::from("WX"), String::from("dB"), String::from("62"), String::from("21"), String::from("ik"), String::from("By"), String::from("EV"), String::from("Tg"), String::from("cV"), String::from("01"), String::from("cn"), String::from("1d"), String::from("lN"), String::from("SZ"), String::from("SW"), String::from("WJ"), String::from("Mt"), String::from("Wm"), String::from("Jq"), String::from("o0"), String::from("Rs"), String::from("jv")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_438() {
    let k = 2;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Xv.7c.KK.aX.ZA.nb.u2.zZ.OD.WR.pk.re.nK.dQ.WD.ng.SD.hk.Wl.sM.ql.G6.Pj.jQ.LJ",
         "Xv.7c.KK.aX.ZA.nb.u2.zZ.OD.WR.pk.re.nK.dQ.WD.ng.SD.hk.Wl.sM.ql.G6.Pj.jQ.LJ.fv.aS.Yy.gL.yr.bP.9Y.Z3.Yt.8M.vu.eS.88.19.gv.iO.PD.DM.RV.KN.z2.8e.Lh.Gt.Jb",
         vec![String::from("fv"), String::from("aS"), String::from("Yy"), String::from("gL"), String::from("yr"), String::from("bP"), String::from("9Y"), String::from("Z3"), String::from("Yt"), String::from("8M"), String::from("vu"), String::from("eS"), String::from("88"), String::from("19"), String::from("gv"), String::from("iO"), String::from("PD"), String::from("DM"), String::from("RV"), String::from("KN"), String::from("z2"), String::from("8e"), String::from("Lh"), String::from("Gt"), String::from("Jb")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_439() {
    let k = 2;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "BT.It.xM.cs.YK.2Q.om.dz.h0.ch.C0.kl.rF.EN.Mu.IK.7i.TA.XG.jc.O4.PF.j1.pn.TC.u9.pR.Qw.9i.MR.KW.Xa.Yj.xf.FG.cB.1v",
         "BT.It.xM.cs.YK.2Q.om.dz.h0.ch.C0.kl.rF.EN.Mu.IK.7i.TA.XG.jc.O4.PF.j1.pn.TC.u9.pR.Qw.9i.MR.KW.Xa.Yj.xf.FG.cB.1v.yE.YQ.Q6.qM.dj.IU.GV.sw.px.fe.iP.G3.QB",
         vec![String::from("yE"), String::from("YQ"), String::from("Q6"), String::from("qM"), String::from("dj"), String::from("IU"), String::from("GV"), String::from("sw"), String::from("px"), String::from("fe"), String::from("iP"), String::from("G3"), String::from("QB")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_440() {
    let k = 2;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "Z0.DV.VQ.Sj.Gp.KY.kA.yH.f6.Qs.sV.wU.1f.Gk.VO.NU.SD.dp.i9.6G.UP.a1.BO.qr.Zp.Mu.jR.Wf.rp.ri.DK.x7.Br.OM.af.ON.EV.kJ.Cy.gQ.50.Qk.Ab.9q.n9.qR.Jg.6F",
         "Z0.DV.VQ.Sj.Gp.KY.kA.yH.f6.Qs.sV.wU.1f.Gk.VO.NU.SD.dp.i9.6G.UP.a1.BO.qr.Zp.Mu.jR.Wf.rp.ri.DK.x7.Br.OM.af.ON.EV.kJ.Cy.gQ.50.Qk.Ab.9q.n9.qR.Jg.6F.cQ.QR",
         vec![String::from("cQ"), String::from("QR")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_441() {
    let k = 2;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "uA.cN.59.8W.mT.l5.Na.4n.Gu.NX.Tp.FF.FU.L0.us.rh.QH.TL.pd.A4.QM.gi.oe.rW.gQ.7M.JB.pN.YM.J2.H4.q8.2Y.xZ.7X.sz.pc.ho.Hk.Q3.vq.HL.9c.sZ.jU.eO.ln.cn.Dh",
         "uA.cN.59.8W.mT.l5.Na.4n.Gu.NX.Tp.FF.FU.L0.us.rh.QH.TL.pd.A4.QM.gi.oe.rW.gQ.7M.JB.pN.YM.J2.H4.q8.2Y.xZ.7X.sz.pc.ho.Hk.Q3.vq.HL.9c.sZ.jU.eO.ln.cn.Dh.aT",
         vec![String::from("aT")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_442() {
    let k = 2;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "12",
         "12.5Y.pS.VZ.12.zl.q0.yi.QC.GG.vE.Ie.qH.G1.j8.lX.LO.kO.N3.ki.jr.5s.GF.Ie.4S.th.nm.Zk.tX.yv.y1.Ke.h6.Jk.yU.7c.kw.CK.Oy.Ag.TL.GF.SQ.ZS.94.lq.7l.Am.rF.rO.KH.M8.56.dB.ct.Fe.hn.5M.0u.my.oa.jn.Ag.U8.vg.pd.lS.9q.Cs.hx.HB.vE.sF.Hv.5m.m2.b1.7z.pg.8F.od.ix.6b.cE.qZ.Sg.Tz.JW.3y.YH.qS.aD.gd.eK.vN.M5.dx.o3.yD.Gw",
         vec![String::from("5Y"), String::from("pS"), String::from("VZ"), String::from("12"), String::from("zl"), String::from("q0"), String::from("yi"), String::from("QC"), String::from("GG"), String::from("vE"), String::from("Ie"), String::from("qH"), String::from("G1"), String::from("j8"), String::from("lX"), String::from("LO"), String::from("kO"), String::from("N3"), String::from("ki"), String::from("jr"), String::from("5s"), String::from("GF"), String::from("Ie"), String::from("4S"), String::from("th"), String::from("nm"), String::from("Zk"), String::from("tX"), String::from("yv"), String::from("y1"), String::from("Ke"), String::from("h6"), String::from("Jk"), String::from("yU"), String::from("7c"), String::from("kw"), String::from("CK"), String::from("Oy"), String::from("Ag"), String::from("TL"), String::from("GF"), String::from("SQ"), String::from("ZS"), String::from("94"), String::from("lq"), String::from("7l"), String::from("Am"), String::from("rF"), String::from("rO"), String::from("KH"), String::from("M8"), String::from("56"), String::from("dB"), String::from("ct"), String::from("Fe"), String::from("hn"), String::from("5M"), String::from("0u"), String::from("my"), String::from("oa"), String::from("jn"), String::from("Ag"), String::from("U8"), String::from("vg"), String::from("pd"), String::from("lS"), String::from("9q"), String::from("Cs"), String::from("hx"), String::from("HB"), String::from("vE"), String::from("sF"), String::from("Hv"), String::from("5m"), String::from("m2"), String::from("b1"), String::from("7z"), String::from("pg"), String::from("8F"), String::from("od"), String::from("ix"), String::from("6b"), String::from("cE"), String::from("qZ"), String::from("Sg"), String::from("Tz"), String::from("JW"), String::from("3y"), String::from("YH"), String::from("qS"), String::from("aD"), String::from("gd"), String::from("eK"), String::from("vN"), String::from("M5"), String::from("dx"), String::from("o3"), String::from("yD"), String::from("Gw")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_443() {
    let k = 2;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "7e.Ep",
         "7e.Ep.ny.it.FQ.GP.PQ.Bd.zN.Y4.2u.V7.IB.dV.pX.cX.WV.nB.8q.ut.9M.7Y.mh.mO.qB.eL.Sn.sO.Kj.jU.uk.jw.MW.9G.Ss.wU.ab.z7.xz.4i.UC.P3.QR.jm.kY.Er.Sy.x3.dz.Ww.rq.iy.9r.0c.GX.kF.nN.5X.o6.Bo.I7.w4.7f.m8.Nu.Rg.um.C1.Zj.ig.to.cb.Zp.cH.f1.am.4Z.DZ.uZ.7Q.P2.i7.JN.Wy.ls.kj.QP.1R.Eu.YN.JM.d1.5R.tI.Ww.RN.fD.vP.qh.Su",
         vec![String::from("ny"), String::from("it"), String::from("FQ"), String::from("GP"), String::from("PQ"), String::from("Bd"), String::from("zN"), String::from("Y4"), String::from("2u"), String::from("V7"), String::from("IB"), String::from("dV"), String::from("pX"), String::from("cX"), String::from("WV"), String::from("nB"), String::from("8q"), String::from("ut"), String::from("9M"), String::from("7Y"), String::from("mh"), String::from("mO"), String::from("qB"), String::from("eL"), String::from("Sn"), String::from("sO"), String::from("Kj"), String::from("jU"), String::from("uk"), String::from("jw"), String::from("MW"), String::from("9G"), String::from("Ss"), String::from("wU"), String::from("ab"), String::from("z7"), String::from("xz"), String::from("4i"), String::from("UC"), String::from("P3"), String::from("QR"), String::from("jm"), String::from("kY"), String::from("Er"), String::from("Sy"), String::from("x3"), String::from("dz"), String::from("Ww"), String::from("rq"), String::from("iy"), String::from("9r"), String::from("0c"), String::from("GX"), String::from("kF"), String::from("nN"), String::from("5X"), String::from("o6"), String::from("Bo"), String::from("I7"), String::from("w4"), String::from("7f"), String::from("m8"), String::from("Nu"), String::from("Rg"), String::from("um"), String::from("C1"), String::from("Zj"), String::from("ig"), String::from("to"), String::from("cb"), String::from("Zp"), String::from("cH"), String::from("f1"), String::from("am"), String::from("4Z"), String::from("DZ"), String::from("uZ"), String::from("7Q"), String::from("P2"), String::from("i7"), String::from("JN"), String::from("Wy"), String::from("ls"), String::from("kj"), String::from("QP"), String::from("1R"), String::from("Eu"), String::from("YN"), String::from("JM"), String::from("d1"), String::from("5R"), String::from("tI"), String::from("Ww"), String::from("RN"), String::from("fD"), String::from("vP"), String::from("qh"), String::from("Su")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_444() {
    let k = 2;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "gq.T3.93.Ss.8N.hS.UJ.q7.vS.yw.f9.ci.H9.n7.W7.ia.06.La.4p.i4.2U.Qr.Vk.0V.Rn",
         "gq.T3.93.Ss.8N.hS.UJ.q7.vS.yw.f9.ci.H9.n7.W7.ia.06.La.4p.i4.2U.Qr.Vk.0V.Rn.b5.Rw.3t.nr.DQ.1P.uF.Qx.gQ.DE.b2.pd.BX.xD.bW.T9.OE.SB.Ez.X1.Bq.MN.BA.fv.vj.g1.Rk.CU.c4.HW.b6.Yo.2N.BQ.aL.xb.cX.Lg.na.7h.4L.Vu.wA.M1.pp.m5.2S.jk.Fj.5b.Z4.V3.wr.RQ.Hq.DF.aO.sS.BQ.kX.nF.PM.qq.CZ.SO.1a.HZ.VQ.4V.0Y.c7.z6.y9.iE.Ps",
         vec![String::from("b5"), String::from("Rw"), String::from("3t"), String::from("nr"), String::from("DQ"), String::from("1P"), String::from("uF"), String::from("Qx"), String::from("gQ"), String::from("DE"), String::from("b2"), String::from("pd"), String::from("BX"), String::from("xD"), String::from("bW"), String::from("T9"), String::from("OE"), String::from("SB"), String::from("Ez"), String::from("X1"), String::from("Bq"), String::from("MN"), String::from("BA"), String::from("fv"), String::from("vj"), String::from("g1"), String::from("Rk"), String::from("CU"), String::from("c4"), String::from("HW"), String::from("b6"), String::from("Yo"), String::from("2N"), String::from("BQ"), String::from("aL"), String::from("xb"), String::from("cX"), String::from("Lg"), String::from("na"), String::from("7h"), String::from("4L"), String::from("Vu"), String::from("wA"), String::from("M1"), String::from("pp"), String::from("m5"), String::from("2S"), String::from("jk"), String::from("Fj"), String::from("5b"), String::from("Z4"), String::from("V3"), String::from("wr"), String::from("RQ"), String::from("Hq"), String::from("DF"), String::from("aO"), String::from("sS"), String::from("BQ"), String::from("kX"), String::from("nF"), String::from("PM"), String::from("qq"), String::from("CZ"), String::from("SO"), String::from("1a"), String::from("HZ"), String::from("VQ"), String::from("4V"), String::from("0Y"), String::from("c7"), String::from("z6"), String::from("y9"), String::from("iE"), String::from("Ps")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_445() {
    let k = 2;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "nM.I3.aP.BO.Ol.Zb.l8.r6.NT.gS.2S.Ey.H1.kW.9b.CH.gn.Om.UD.HZ.Ql.jx.fq.pz.ET.4P.2Z.cm.wE.J1.Jy.HW.Ye.wB.iB.79.yl.Qt.Hn.ec.yW.XM.hg.d8.fS.Cv.ob.fO.jt.JI",
         "nM.I3.aP.BO.Ol.Zb.l8.r6.NT.gS.2S.Ey.H1.kW.9b.CH.gn.Om.UD.HZ.Ql.jx.fq.pz.ET.4P.2Z.cm.wE.J1.Jy.HW.Ye.wB.iB.79.yl.Qt.Hn.ec.yW.XM.hg.d8.fS.Cv.ob.fO.jt.JI.64.tO.TT.HO.2A.Z2.um.Yt.M9.YS.fa.RC.uy.HF.Nt.3X.Xw.xc.UA.Bg.2m.GN.2h.Q1.ps.xW.zB.Ec.lp.S3.e6.Xz.we.d9.rR.QC.BI.s5.7u.gi.Ab.52.sW.FF.G6.5r.zB.xE.cZ.AH",
         vec![String::from("64"), String::from("tO"), String::from("TT"), String::from("HO"), String::from("2A"), String::from("Z2"), String::from("um"), String::from("Yt"), String::from("M9"), String::from("YS"), String::from("fa"), String::from("RC"), String::from("uy"), String::from("HF"), String::from("Nt"), String::from("3X"), String::from("Xw"), String::from("xc"), String::from("UA"), String::from("Bg"), String::from("2m"), String::from("GN"), String::from("2h"), String::from("Q1"), String::from("ps"), String::from("xW"), String::from("zB"), String::from("Ec"), String::from("lp"), String::from("S3"), String::from("e6"), String::from("Xz"), String::from("we"), String::from("d9"), String::from("rR"), String::from("QC"), String::from("BI"), String::from("s5"), String::from("7u"), String::from("gi"), String::from("Ab"), String::from("52"), String::from("sW"), String::from("FF"), String::from("G6"), String::from("5r"), String::from("zB"), String::from("xE"), String::from("cZ"), String::from("AH")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_446() {
    let k = 2;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "TI.Jl.3d.JX.TH.xJ.6S.dh.9J.uX.lP.in.tQ.lG.rl.rE.n4.yt.4X.yF.TP.Rf.hE.eL.Aj.yy.ki.gO.Fv.P5.6T.Mv.ct.TC.Sw.ul.gQ.Lj.0k.O4.BX.eZ.iD.ZG.Zr.CI.1e.1U.2K.z0.oD.tS.4z.dq.iU.C3.4O.2L.j5.8V.dM.pQ.BX.df.te.dr.c2.NO.7i.sq.zi.nI.ZY.xF.ef",
         "TI.Jl.3d.JX.TH.xJ.6S.dh.9J.uX.lP.in.tQ.lG.rl.rE.n4.yt.4X.yF.TP.Rf.hE.eL.Aj.yy.ki.gO.Fv.P5.6T.Mv.ct.TC.Sw.ul.gQ.Lj.0k.O4.BX.eZ.iD.ZG.Zr.CI.1e.1U.2K.z0.oD.tS.4z.dq.iU.C3.4O.2L.j5.8V.dM.pQ.BX.df.te.dr.c2.NO.7i.sq.zi.nI.ZY.xF.ef.LJ.0s.Bh.KQ.0j.Aq.M9.IQ.lM.Fo.AS.k2.62.Wo.Qv.ox.7h.Qk.cC.Fk.Bd.cH.bn.2r.CU",
         vec![String::from("LJ"), String::from("0s"), String::from("Bh"), String::from("KQ"), String::from("0j"), String::from("Aq"), String::from("M9"), String::from("IQ"), String::from("lM"), String::from("Fo"), String::from("AS"), String::from("k2"), String::from("62"), String::from("Wo"), String::from("Qv"), String::from("ox"), String::from("7h"), String::from("Qk"), String::from("cC"), String::from("Fk"), String::from("Bd"), String::from("cH"), String::from("bn"), String::from("2r"), String::from("CU")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_447() {
    let k = 2;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "QV.r0.ll.Jy.yU.5Q.00.Lu.1U.AX.nI.iw.Ip.q7.eV.iN.BN.X8.Ug.sq.H9.2A.Kd.hU.cX.Rz.bI.OA.jY.3x.ZH.7l.B2.pS.9E.LU.3P.1w.81.cL.24.jP.sE.Ay.Rq.Sn.N5.RD.QT.bg.yI.0Z.7T.nT.ei.gJ.Xl.nd.Je.2e.Hi.SR.lg.to.1x.3h.tF.sq.O0.ms.pt.oi.Ct.bj.ac.oS.bi.n0.JN.0o.za.E0.xk.Pc.O3.xg.ot.Jp.eP.PA.86.pW.mG.an.On.f1.Z5.ad",
         "QV.r0.ll.Jy.yU.5Q.00.Lu.1U.AX.nI.iw.Ip.q7.eV.iN.BN.X8.Ug.sq.H9.2A.Kd.hU.cX.Rz.bI.OA.jY.3x.ZH.7l.B2.pS.9E.LU.3P.1w.81.cL.24.jP.sE.Ay.Rq.Sn.N5.RD.QT.bg.yI.0Z.7T.nT.ei.gJ.Xl.nd.Je.2e.Hi.SR.lg.to.1x.3h.tF.sq.O0.ms.pt.oi.Ct.bj.ac.oS.bi.n0.JN.0o.za.E0.xk.Pc.O3.xg.ot.Jp.eP.PA.86.pW.mG.an.On.f1.Z5.ad.W9.kD",
         vec![String::from("W9"), String::from("kD")],
    );
}

#[test]
fn unbounded_hibe_auto_gen_test_448() {
    let k = 2;
    let gamma = 256;
    let scheme = UnboundedHIBE::new(k, gamma);
    test_hibe_multi_delegate_ok(
         scheme,
         "wh.eh.m6.nK.MA.9K.qI.V0.Tg.Ng.7q.vc.ec.pU.hj.Fn.zG.wK.Es.Xw.NG.z9.wA.2m.O5.KL.L1.vp.fI.31.O2.5Y.KG.ni.gN.x3.pV.dp.W0.H2.Nm.gJ.nx.Kq.si.Xg.Op.4d.uG.7V.nf.Ip.UM.Jt.6M.oP.QK.yg.0z.PN.WS.Po.lP.sX.Ja.Ir.7v.CW.3N.kI.CV.xT.sB.pe.az.co.Tx.vp.pb.Pt.gn.AA.0f.eH.x8.sV.kE.UT.1k.Lu.3p.JW.eO.hP.iu.9h.Wi.Uk.JF",
         "wh.eh.m6.nK.MA.9K.qI.V0.Tg.Ng.7q.vc.ec.pU.hj.Fn.zG.wK.Es.Xw.NG.z9.wA.2m.O5.KL.L1.vp.fI.31.O2.5Y.KG.ni.gN.x3.pV.dp.W0.H2.Nm.gJ.nx.Kq.si.Xg.Op.4d.uG.7V.nf.Ip.UM.Jt.6M.oP.QK.yg.0z.PN.WS.Po.lP.sX.Ja.Ir.7v.CW.3N.kI.CV.xT.sB.pe.az.co.Tx.vp.pb.Pt.gn.AA.0f.eH.x8.sV.kE.UT.1k.Lu.3p.JW.eO.hP.iu.9h.Wi.Uk.JF.GS",
         vec![String::from("GS")],
    );
}

