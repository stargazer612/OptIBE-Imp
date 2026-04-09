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
   test_hibe_decrypt_ok(scheme, "dN", "dN.j0.8W.4V.u7.Ms.fT.w1.Lo.nx");
}

#[test]
fn aclwr_auto_gen_test_10() {
   let scheme = ACLWR::new();
   test_hibe_decrypt_ok(scheme, "TC.wf", "TC.wf.tM.jO.Jn.6U.YU.Uv.SP.2k");
}

#[test]
fn aclwr_auto_gen_test_11() {
   let scheme = ACLWR::new();
   test_hibe_decrypt_ok(scheme, "Ch.aB.lg.CC.R7", "Ch.aB.lg.CC.R7.4t.J9.HI.bk.Hg");
}

#[test]
fn aclwr_auto_gen_test_12() {
   let scheme = ACLWR::new();
   test_hibe_decrypt_ok(scheme, "8z.k5.oa.Vs.il.2s.WH", "8z.k5.oa.Vs.il.2s.WH.3d.PQ.Js");
}

#[test]
fn aclwr_auto_gen_test_13() {
   let scheme = ACLWR::new();
   test_hibe_decrypt_ok(scheme, "pt.4c.wT.eB.IR.kr.sM.Xs", "pt.4c.wT.eB.IR.kr.sM.Xs.h9.jV");
}

#[test]
fn aclwr_auto_gen_test_14() {
   let scheme = ACLWR::new();
   test_hibe_decrypt_ok(scheme, "Xc.So.FE.L3.i7.5n.Up.t6.Du", "Xc.So.FE.L3.i7.5n.Up.t6.Du.uW");
}

#[test]
fn aclwr_auto_gen_test_15() {
   let scheme = ACLWR::new();
   test_hibe_decrypt_ok(scheme, "Sj.Ah.lo.xW.eS.vf.WV.4t.Rm.BX", "Sj.Ah.lo.xW.eS.vf.WV.4t.Rm.BX");
}

#[test]
fn aclwr_auto_gen_test_16() {
   let scheme = ACLWR::new();
   test_hibe_decrypt_ok(scheme, "K8", "K8.d0.ac.Ya.dI.Gg.ve.j6.J1.Hi.rV.UC.fY.CZ.Uy.sE.El.IL.fU.1s.6A.pV.rO.nB.kV.rB.W1.G7.kU.SC.8y.S1.iD.2B.oJ.Au.To.QC.rF.9Z.k8.Zu.B3.3y.sZ.WC.Yi.75.0N.oy");
}

#[test]
fn aclwr_auto_gen_test_17() {
   let scheme = ACLWR::new();
   test_hibe_decrypt_ok(scheme, "ws.OA", "ws.OA.sE.xg.qJ.OY.vB.IR.CN.Fy.TO.iN.R4.OM.Um.er.C6.E9.xH.TN.bm.sM.fK.Oj.Vt.KC.iV.yE.2D.6r.BF.F5.UX.Qg.1g.st.Pp.LP.TI.OU.df.z5.Yj.wB.2O.d8.TG.0C.XA.Qu");
}

#[test]
fn aclwr_auto_gen_test_18() {
   let scheme = ACLWR::new();
   test_hibe_decrypt_ok(scheme, "0k.Y3.9C.ll.RN.Fb.97.Su.Rl.YN.hy.MH", "0k.Y3.9C.ll.RN.Fb.97.Su.Rl.YN.hy.MH.M2.UO.lu.oE.Yu.wL.GW.an.j6.G3.et.pT.RR.Zn.oB.pq.HF.T3.qm.wv.1w.IJ.wO.bH.KD.PM.lK.QU.aV.PI.cr.pq.No.ea.Vz.xj.Tz.4V");
}

#[test]
fn aclwr_auto_gen_test_19() {
   let scheme = ACLWR::new();
   test_hibe_decrypt_ok(scheme, "22.S0.bR.Sm.Ua.PX.ck.16.9w.KA.oE.DT.3b.dO.CU.mr.y9.vt.RN.xl.Za.vx.z4.Le.ty", "22.S0.bR.Sm.Ua.PX.ck.16.9w.KA.oE.DT.3b.dO.CU.mr.y9.vt.RN.xl.Za.vx.z4.Le.ty.Wh.t4.z7.xF.tx.xu.UO.rd.uZ.Tk.Bv.al.zk.26.xb.WX.mr.oy.8i.RL.Dc.IE.Lh.Vf.VM");
}

#[test]
fn aclwr_auto_gen_test_20() {
   let scheme = ACLWR::new();
   test_hibe_decrypt_ok(scheme, "pY.pS.6U.Fm.tf.i8.rk.vf.81.Ky.Nm.iS.Ro.Kt.Q7.ww.cA.Wh.YM.zw.MG.s7.iT.e7.xc.Id.1B.1U.Ps.Ny.Ki.er.ga.ct.CH.3v.8s", "pY.pS.6U.Fm.tf.i8.rk.vf.81.Ky.Nm.iS.Ro.Kt.Q7.ww.cA.Wh.YM.zw.MG.s7.iT.e7.xc.Id.1B.1U.Ps.Ny.Ki.er.ga.ct.CH.3v.8s.Dr.mp.tU.ft.YZ.9M.UL.Ky.7M.cY.qh.LA.cQ");
}

#[test]
fn aclwr_auto_gen_test_21() {
   let scheme = ACLWR::new();
   test_hibe_decrypt_ok(scheme, "HN.Dc.xM.PZ.ie.sp.ZS.Nc.eY.MJ.v6.TO.Ba.47.Gv.Ta.h6.C4.Q3.KB.ni.T9.EA.8g.6S.cC.1i.SZ.mo.NQ.Md.iW.dH.9n.4n.JU.D3.m9.o6.d7.50.cy.jx.kb.ij.54.Zu.Tg", "HN.Dc.xM.PZ.ie.sp.ZS.Nc.eY.MJ.v6.TO.Ba.47.Gv.Ta.h6.C4.Q3.KB.ni.T9.EA.8g.6S.cC.1i.SZ.mo.NQ.Md.iW.dH.9n.4n.JU.D3.m9.o6.d7.50.cy.jx.kb.ij.54.Zu.Tg.O8.bF");
}

#[test]
fn aclwr_auto_gen_test_22() {
   let scheme = ACLWR::new();
   test_hibe_decrypt_ok(scheme, "3h.WI.0S.pE.Ep.5h.rU.Xn.gs.Ha.Wy.MG.kQ.ao.LB.Oc.xJ.WT.Jo.46.V7.Hz.j9.R6.ti.pM.o0.5Y.NO.x3.ov.ez.U6.ES.nP.Ve.Ol.og.uA.AA.xx.76.A9.6W.fv.xI.Jj.Oh.lQ", "3h.WI.0S.pE.Ep.5h.rU.Xn.gs.Ha.Wy.MG.kQ.ao.LB.Oc.xJ.WT.Jo.46.V7.Hz.j9.R6.ti.pM.o0.5Y.NO.x3.ov.ez.U6.ES.nP.Ve.Ol.og.uA.AA.xx.76.A9.6W.fv.xI.Jj.Oh.lQ.rt");
}

#[test]
fn aclwr_auto_gen_test_23() {
   let scheme = ACLWR::new();
   test_hibe_decrypt_ok(scheme, "wq.pF.sd.yG.vd.1L.dR.Qt.8L.wb.fG.Hb.AM.L7.1S.bw.Sv.mX.Ax.iK.T1.7x.AR.Dz.vq.cr.JW.nr.Mk.x2.Oy.sF.cJ.1E.We.MU.B0.pF.sP.y5.2O.xT.fx.0P.Wv.Rm.m6.Bv.8s.Yq", "wq.pF.sd.yG.vd.1L.dR.Qt.8L.wb.fG.Hb.AM.L7.1S.bw.Sv.mX.Ax.iK.T1.7x.AR.Dz.vq.cr.JW.nr.Mk.x2.Oy.sF.cJ.1E.We.MU.B0.pF.sP.y5.2O.xT.fx.0P.Wv.Rm.m6.Bv.8s.Yq");
}

#[test]
fn aclwr_auto_gen_test_24() {
   let scheme = ACLWR::new();
   test_hibe_decrypt_ok(scheme, "su", "su.0S.XN.Qs.KW.VR.D4.up.fK.Pg.63.tV.TN.s0.mk.SE.P2.UD.UE.ru.wH.Pl.hr.Kc.a6.kP.Ey.SF.VF.4e.WX.ZT.nu.Y2.xa.AI.Kw.Vr.Ln.Te.0U.3r.r6.xw.XJ.um.3a.6n.YB.5L.bH.0a.Mg.Ea.hz.2k.6m.Zy.Ov.ax.cO.IY.Cb.h9.ad.4x.gd.zk.fm.Uy.fQ.SV.Kx.Bm.Ff.72.PS.D1.EI.9Q.PW.Pu.nU.Cv.8q.vN.Mj.UV.ai.tH.7P.b7.fr.wB.To.ot.op.4A.fM.b8");
}

#[test]
fn aclwr_auto_gen_test_25() {
   let scheme = ACLWR::new();
   test_hibe_decrypt_ok(scheme, "0p.PG", "0p.PG.to.3U.aL.55.oc.CW.Bh.DV.Zc.DX.xB.DF.Tr.5C.GM.Ba.2z.xT.r5.ba.0o.Ix.eG.rS.iB.v4.67.Xq.21.Ac.K1.Na.UU.jY.Dr.sT.ul.Sn.IU.Zj.dg.5u.6j.pK.6Z.yN.sb.Fs.Yj.sQ.jE.ay.l0.4B.Yg.9S.RJ.5d.hw.AN.ca.ZT.s9.d1.2O.pG.hF.5n.5w.7I.JW.0d.qj.Xs.r3.hw.wQ.P3.NV.xE.Oo.f0.fT.Mi.tv.5Q.8e.0a.RM.JR.zR.oM.8y.Ur.gE.DA.dp.L6");
}

#[test]
fn aclwr_auto_gen_test_26() {
   let scheme = ACLWR::new();
   test_hibe_decrypt_ok(scheme, "FV.1s.uy.HP.ve.Yg.ZN.SH.HN.EB.Qd.DI.97.L0.1o.GB.Mg.hb.HY.Pg.sU.qS.OP.CT.Ph", "FV.1s.uy.HP.ve.Yg.ZN.SH.HN.EB.Qd.DI.97.L0.1o.GB.Mg.hb.HY.Pg.sU.qS.OP.CT.Ph.IK.5m.if.uN.gn.jx.St.n9.P5.Pi.Lb.Jq.4P.4E.YP.nn.eT.yY.g9.XT.ak.r8.8F.3H.xu.TV.Yu.14.Hc.zI.LA.lR.TZ.ph.Xq.Py.al.8C.Mc.q0.gY.uU.di.0a.JV.Wp.jR.MZ.6E.Ie.yP.R8.fW.h0.56.tV.Gx.97.fh.kM.Mq.Nw.IW.CO.uA.Km.8S.Ps.Rl.yT.jl.Pj.tF.hb.RB");
}

#[test]
fn aclwr_auto_gen_test_27() {
   let scheme = ACLWR::new();
   test_hibe_decrypt_ok(scheme, "yO.WR.Id.mP.kT.Ls.vJ.ZO.c3.7c.zT.R2.pl.M7.zZ.Yg.Qz.LL.Im.gp.9Z.ZZ.Te.y6.Ao.Cp.cW.E2.tm.XQ.a6.mT.WK.Zc.7l.Yq.HW.ZD.Wm.oW.RJ.uE.5P.lr.fT.hg.gm.Ds.FT.Hx", "yO.WR.Id.mP.kT.Ls.vJ.ZO.c3.7c.zT.R2.pl.M7.zZ.Yg.Qz.LL.Im.gp.9Z.ZZ.Te.y6.Ao.Cp.cW.E2.tm.XQ.a6.mT.WK.Zc.7l.Yq.HW.ZD.Wm.oW.RJ.uE.5P.lr.fT.hg.gm.Ds.FT.Hx.UI.d1.3T.UB.vz.PR.Xt.Sl.ry.Xz.Eh.h6.Tw.X7.rI.bN.4o.un.dc.ow.8X.Zb.Yb.AK.6K.FZ.ov.Kf.rg.1B.Tw.a6.wV.Sd.zg.3y.bc.w2.el.eM.cG.T6.1L.MU.7F.wx.g1.S0.Dn.Cs");
}

#[test]
fn aclwr_auto_gen_test_28() {
   let scheme = ACLWR::new();
   test_hibe_decrypt_ok(scheme, "Fn.ip.it.Rz.gq.bS.Q9.Ip.JL.4I.N6.3e.v9.J2.Xz.Cb.pp.8Q.Bp.U5.ss.IF.xL.Pb.14.I9.Pj.9Q.2C.C0.EP.1G.5W.nL.G2.Tx.hQ.kf.nN.uS.vu.kJ.De.Ua.H8.Ba.cl.KG.t2.1U.yN.US.WE.tS.JC.u1.6c.uO.jk.Z9.1v.cU.9F.vM.WU.q4.Jy.DL.gz.La.QL.iX.cD.sY.NQ", "Fn.ip.it.Rz.gq.bS.Q9.Ip.JL.4I.N6.3e.v9.J2.Xz.Cb.pp.8Q.Bp.U5.ss.IF.xL.Pb.14.I9.Pj.9Q.2C.C0.EP.1G.5W.nL.G2.Tx.hQ.kf.nN.uS.vu.kJ.De.Ua.H8.Ba.cl.KG.t2.1U.yN.US.WE.tS.JC.u1.6c.uO.jk.Z9.1v.cU.9F.vM.WU.q4.Jy.DL.gz.La.QL.iX.cD.sY.NQ.LA.RO.kO.Tu.9u.1j.uz.0S.c6.lL.ur.w3.3A.g9.3H.nc.hs.zt.Ju.yQ.fN.QZ.Uo.oQ.2h");
}

#[test]
fn aclwr_auto_gen_test_29() {
   let scheme = ACLWR::new();
   test_hibe_decrypt_ok(scheme, "U6.P3.EA.aR.Hm.m8.qW.xP.Vz.Fj.Zy.Al.b2.Vp.kA.5a.wX.wr.Pj.zh.gL.gs.dU.30.nH.Yr.gb.Ld.Uy.68.e5.Gg.YN.Gv.1u.P5.mT.ke.Gz.lq.JP.c1.Uj.gv.lA.ai.mE.eG.hJ.hh.SJ.p5.Ya.t5.j3.sr.hE.gM.BL.Ik.qg.6g.aH.I8.ju.DM.dl.xM.O8.j9.e4.Mm.wm.vE.mm.EM.eG.rR.vJ.96.BW.nx.eZ.1H.Xd.ke.hO.6n.Pi.Cb.Hp.gR.kY.Uq.X7.JN.8T.Xm", "U6.P3.EA.aR.Hm.m8.qW.xP.Vz.Fj.Zy.Al.b2.Vp.kA.5a.wX.wr.Pj.zh.gL.gs.dU.30.nH.Yr.gb.Ld.Uy.68.e5.Gg.YN.Gv.1u.P5.mT.ke.Gz.lq.JP.c1.Uj.gv.lA.ai.mE.eG.hJ.hh.SJ.p5.Ya.t5.j3.sr.hE.gM.BL.Ik.qg.6g.aH.I8.ju.DM.dl.xM.O8.j9.e4.Mm.wm.vE.mm.EM.eG.rR.vJ.96.BW.nx.eZ.1H.Xd.ke.hO.6n.Pi.Cb.Hp.gR.kY.Uq.X7.JN.8T.Xm.ch.fQ");
}

#[test]
fn aclwr_auto_gen_test_30() {
   let scheme = ACLWR::new();
   test_hibe_decrypt_ok(scheme, "DK.vO.zj.Fw.f1.9X.AN.93.6H.j0.QT.xZ.KP.kU.21.YO.oD.1U.tD.sn.yQ.rd.If.8J.4r.bk.Pw.Ud.P2.T0.Ch.vx.Aq.ht.RD.vH.VF.T9.PD.kP.IO.wX.PE.QF.H2.tB.SU.mN.uH.EU.uv.Jb.5H.2f.ho.kh.o6.eI.Iq.Kr.iw.BJ.er.QR.Zt.L4.JK.K8.xS.gJ.zE.ZD.L7.xx.CI.4r.qL.eB.xU.Uz.mF.hJ.sf.Vy.XE.wb.rs.J4.JJ.sJ.Ux.VE.ym.Aw.Ly.3s.pJ.Bz.w9", "DK.vO.zj.Fw.f1.9X.AN.93.6H.j0.QT.xZ.KP.kU.21.YO.oD.1U.tD.sn.yQ.rd.If.8J.4r.bk.Pw.Ud.P2.T0.Ch.vx.Aq.ht.RD.vH.VF.T9.PD.kP.IO.wX.PE.QF.H2.tB.SU.mN.uH.EU.uv.Jb.5H.2f.ho.kh.o6.eI.Iq.Kr.iw.BJ.er.QR.Zt.L4.JK.K8.xS.gJ.zE.ZD.L7.xx.CI.4r.qL.eB.xU.Uz.mF.hJ.sf.Vy.XE.wb.rs.J4.JJ.sJ.Ux.VE.ym.Aw.Ly.3s.pJ.Bz.w9.8D");
}

#[test]
fn aclwr_auto_gen_test_31() {
   let scheme = ACLWR::new();
   test_hibe_decrypt_ok(scheme, "yA.XT.dk.Fv.BJ.8b.Hc.VX.cV.1G.SB.Ha.gM.g3.Cy.SM.GU.Dx.lx.Lz.VC.Wf.Gj.qe.en.j7.gB.Gp.xE.7i.ES.P1.R4.9o.vS.nB.ku.W7.MM.uk.4r.09.PM.rQ.NP.Up.Ml.rK.Q0.51.9u.q4.uP.Sr.Cx.8G.XP.wa.pU.O8.mw.XG.o1.5F.W3.fE.d1.e3.qE.Br.LZ.XV.8T.KF.RQ.cl.iR.NJ.4T.bS.ER.bN.rP.nj.7t.XZ.cS.nt.65.Dm.me.aw.mz.pg.eF.Mk.7R.xY.YO.UU", "yA.XT.dk.Fv.BJ.8b.Hc.VX.cV.1G.SB.Ha.gM.g3.Cy.SM.GU.Dx.lx.Lz.VC.Wf.Gj.qe.en.j7.gB.Gp.xE.7i.ES.P1.R4.9o.vS.nB.ku.W7.MM.uk.4r.09.PM.rQ.NP.Up.Ml.rK.Q0.51.9u.q4.uP.Sr.Cx.8G.XP.wa.pU.O8.mw.XG.o1.5F.W3.fE.d1.e3.qE.Br.LZ.XV.8T.KF.RQ.cl.iR.NJ.4T.bS.ER.bN.rP.nj.7t.XZ.cS.nt.65.Dm.me.aw.mz.pg.eF.Mk.7R.xY.YO.UU");
}

#[test]
fn ac_lwr_auto_gen_test_32() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
         scheme,
         "K7",
         "K7.Fb",
         vec![String::from("Fb")],
    );
}

#[test]
fn ac_lwr_auto_gen_test_33() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
         scheme,
         "Sf",
         "Sf.9W.LJ.YN.hp",
         vec![String::from("9W"), String::from("LJ"), String::from("YN"), String::from("hp")],
    );
}

#[test]
fn ac_lwr_auto_gen_test_34() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
         scheme,
         "4P.Cz",
         "4P.Cz.Bi.er.la",
         vec![String::from("Bi"), String::from("er"), String::from("la")],
    );
}

#[test]
fn ac_lwr_auto_gen_test_35() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
         scheme,
         "qt.P6.gA",
         "qt.P6.gA.Y1.hR",
         vec![String::from("Y1"), String::from("hR")],
    );
}

#[test]
fn ac_lwr_auto_gen_test_36() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
         scheme,
         "si.Nv.Ev.HB",
         "si.Nv.Ev.HB.h7",
         vec![String::from("h7")],
    );
}

#[test]
fn ac_lwr_auto_gen_test_37() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
         scheme,
         "Se",
         "Se.QJ.fB.GS.yM.ds.QF.bT.ih.DO",
         vec![String::from("QJ"), String::from("fB"), String::from("GS"), String::from("yM"), String::from("ds"), String::from("QF"), String::from("bT"), String::from("ih"), String::from("DO")],
    );
}

#[test]
fn ac_lwr_auto_gen_test_38() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
         scheme,
         "LF.BJ",
         "LF.BJ.WV.nT.yr.b4.ds.Bg.iB.sg",
         vec![String::from("WV"), String::from("nT"), String::from("yr"), String::from("b4"), String::from("ds"), String::from("Bg"), String::from("iB"), String::from("sg")],
    );
}

#[test]
fn ac_lwr_auto_gen_test_39() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
         scheme,
         "da.g7.jG.Jh.qA",
         "da.g7.jG.Jh.qA.Cr.xq.Oc.OA.St",
         vec![String::from("Cr"), String::from("xq"), String::from("Oc"), String::from("OA"), String::from("St")],
    );
}

#[test]
fn ac_lwr_auto_gen_test_40() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
         scheme,
         "e0.By.1n.JF.Fb.3S.aj",
         "e0.By.1n.JF.Fb.3S.aj.EU.wC.nM",
         vec![String::from("EU"), String::from("wC"), String::from("nM")],
    );
}

#[test]
fn ac_lwr_auto_gen_test_41() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
         scheme,
         "jh.IG.8Y.xc.8Q.P7.8t.N2",
         "jh.IG.8Y.xc.8Q.P7.8t.N2.gW.i7",
         vec![String::from("gW"), String::from("i7")],
    );
}

#[test]
fn ac_lwr_auto_gen_test_42() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
         scheme,
         "Xg.p7.Q1.R6.lv.DU.QK.MO.31",
         "Xg.p7.Q1.R6.lv.DU.QK.MO.31.2h",
         vec![String::from("2h")],
    );
}

#[test]
fn ac_lwr_auto_gen_test_43() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
         scheme,
         "Ex",
         "Ex.9P.iQ.EF.1M.I4.zv.Q5.wE.RI.Uw.ez.ES.ZS.vq.jW.fh.AU.gw.Vg.bN.OI.3v.np.mC.xI.3H.Mv.zb.QM.pN.Sk.gI.rP.fE.KM.mo.cl.zm.Lt.tK.5Z.Wn.Md.w0.8a.JS.LL.fy.pm",
         vec![String::from("9P"), String::from("iQ"), String::from("EF"), String::from("1M"), String::from("I4"), String::from("zv"), String::from("Q5"), String::from("wE"), String::from("RI"), String::from("Uw"), String::from("ez"), String::from("ES"), String::from("ZS"), String::from("vq"), String::from("jW"), String::from("fh"), String::from("AU"), String::from("gw"), String::from("Vg"), String::from("bN"), String::from("OI"), String::from("3v"), String::from("np"), String::from("mC"), String::from("xI"), String::from("3H"), String::from("Mv"), String::from("zb"), String::from("QM"), String::from("pN"), String::from("Sk"), String::from("gI"), String::from("rP"), String::from("fE"), String::from("KM"), String::from("mo"), String::from("cl"), String::from("zm"), String::from("Lt"), String::from("tK"), String::from("5Z"), String::from("Wn"), String::from("Md"), String::from("w0"), String::from("8a"), String::from("JS"), String::from("LL"), String::from("fy"), String::from("pm")],
    );
}

#[test]
fn ac_lwr_auto_gen_test_44() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
         scheme,
         "bR.r1",
         "bR.r1.K1.sk.63.P2.Uo.BH.wl.jF.03.ay.hI.QE.wN.IN.Ql.70.0q.ge.aD.At.OR.2u.mM.cY.GB.3y.DK.KU.DD.0O.rK.nV.7T.Jf.hX.3K.Ye.8V.83.od.ll.Tk.cI.8R.Tb.J9.Vf.pm",
         vec![String::from("K1"), String::from("sk"), String::from("63"), String::from("P2"), String::from("Uo"), String::from("BH"), String::from("wl"), String::from("jF"), String::from("03"), String::from("ay"), String::from("hI"), String::from("QE"), String::from("wN"), String::from("IN"), String::from("Ql"), String::from("70"), String::from("0q"), String::from("ge"), String::from("aD"), String::from("At"), String::from("OR"), String::from("2u"), String::from("mM"), String::from("cY"), String::from("GB"), String::from("3y"), String::from("DK"), String::from("KU"), String::from("DD"), String::from("0O"), String::from("rK"), String::from("nV"), String::from("7T"), String::from("Jf"), String::from("hX"), String::from("3K"), String::from("Ye"), String::from("8V"), String::from("83"), String::from("od"), String::from("ll"), String::from("Tk"), String::from("cI"), String::from("8R"), String::from("Tb"), String::from("J9"), String::from("Vf"), String::from("pm")],
    );
}

#[test]
fn ac_lwr_auto_gen_test_45() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
         scheme,
         "Q9.eb.xO.2G.3Q.Hy.1B.TF.61.Pj.cq.xf",
         "Q9.eb.xO.2G.3Q.Hy.1B.TF.61.Pj.cq.xf.kR.X4.a2.0m.Hk.us.0H.6E.Tn.Fn.Mj.TO.aM.nN.Ib.wO.fA.xH.iD.OI.Tu.JP.aV.p6.lO.X2.be.Ov.70.qp.TD.kW.5m.6e.Fr.Wn.Vp.6l",
         vec![String::from("kR"), String::from("X4"), String::from("a2"), String::from("0m"), String::from("Hk"), String::from("us"), String::from("0H"), String::from("6E"), String::from("Tn"), String::from("Fn"), String::from("Mj"), String::from("TO"), String::from("aM"), String::from("nN"), String::from("Ib"), String::from("wO"), String::from("fA"), String::from("xH"), String::from("iD"), String::from("OI"), String::from("Tu"), String::from("JP"), String::from("aV"), String::from("p6"), String::from("lO"), String::from("X2"), String::from("be"), String::from("Ov"), String::from("70"), String::from("qp"), String::from("TD"), String::from("kW"), String::from("5m"), String::from("6e"), String::from("Fr"), String::from("Wn"), String::from("Vp"), String::from("6l")],
    );
}

#[test]
fn ac_lwr_auto_gen_test_46() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
         scheme,
         "zz.ER.8D.c8.yd.7U.yX.RS.Bj.KN.Wz.Bk.nY.FP.6N.dw.Hq.0u.tY.Nf.DM.TM.qf.H1.84",
         "zz.ER.8D.c8.yd.7U.yX.RS.Bj.KN.Wz.Bk.nY.FP.6N.dw.Hq.0u.tY.Nf.DM.TM.qf.H1.84.XR.mg.7F.pn.MD.UR.ti.ui.wC.eJ.pr.dR.Gc.qJ.e0.1B.E2.8I.12.Sd.2V.xf.JT.Pi.Sj",
         vec![String::from("XR"), String::from("mg"), String::from("7F"), String::from("pn"), String::from("MD"), String::from("UR"), String::from("ti"), String::from("ui"), String::from("wC"), String::from("eJ"), String::from("pr"), String::from("dR"), String::from("Gc"), String::from("qJ"), String::from("e0"), String::from("1B"), String::from("E2"), String::from("8I"), String::from("12"), String::from("Sd"), String::from("2V"), String::from("xf"), String::from("JT"), String::from("Pi"), String::from("Sj")],
    );
}

#[test]
fn ac_lwr_auto_gen_test_47() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
         scheme,
         "Hn.sl.ze.Bt.NT.OX.Nh.MO.Ki.LA.b0.2t.P8.Hs.59.ST.Gn.0I.dr.Py.UF.rz.SO.KU.B4.9d.Dx.wi.cB.23.4h.0j.Qy.Q8.gR.we.Td",
         "Hn.sl.ze.Bt.NT.OX.Nh.MO.Ki.LA.b0.2t.P8.Hs.59.ST.Gn.0I.dr.Py.UF.rz.SO.KU.B4.9d.Dx.wi.cB.23.4h.0j.Qy.Q8.gR.we.Td.U3.Sk.S0.by.z0.VB.mb.OF.Nd.KL.nZ.Ok.oU",
         vec![String::from("U3"), String::from("Sk"), String::from("S0"), String::from("by"), String::from("z0"), String::from("VB"), String::from("mb"), String::from("OF"), String::from("Nd"), String::from("KL"), String::from("nZ"), String::from("Ok"), String::from("oU")],
    );
}

#[test]
fn ac_lwr_auto_gen_test_48() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
         scheme,
         "Dh.I3.QD.8a.cN.4z.5Q.CM.R7.X1.dj.aY.7A.M4.uy.Lu.OT.wj.aM.Zx.al.La.XX.gN.rh.iS.gV.Um.pQ.Pm.oj.s7.A7.kz.iw.e5.xP.oI.mT.VF.Og.dy.FZ.S6.xk.hP.bg.ZL",
         "Dh.I3.QD.8a.cN.4z.5Q.CM.R7.X1.dj.aY.7A.M4.uy.Lu.OT.wj.aM.Zx.al.La.XX.gN.rh.iS.gV.Um.pQ.Pm.oj.s7.A7.kz.iw.e5.xP.oI.mT.VF.Og.dy.FZ.S6.xk.hP.bg.ZL.WU.QF",
         vec![String::from("WU"), String::from("QF")],
    );
}

#[test]
fn ac_lwr_auto_gen_test_49() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
         scheme,
         "p1.90.Xj.Lv.KD.k3.td.h7.cq.Mo.Cq.HM.bz.S7.PV.gx.wF.lU.l7.Uw.F1.pk.YL.M1.VN.Vj.VE.nE.yQ.mK.Sr.O8.uM.QI.pf.SL.Eb.hz.ui.50.oi.r8.QS.p3.M8.yU.Eo.Rd.Ee",
         "p1.90.Xj.Lv.KD.k3.td.h7.cq.Mo.Cq.HM.bz.S7.PV.gx.wF.lU.l7.Uw.F1.pk.YL.M1.VN.Vj.VE.nE.yQ.mK.Sr.O8.uM.QI.pf.SL.Eb.hz.ui.50.oi.r8.QS.p3.M8.yU.Eo.Rd.Ee.8f",
         vec![String::from("8f")],
    );
}

#[test]
fn ac_lwr_auto_gen_test_50() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
         scheme,
         "EQ",
         "EQ.Tf.Fc.ny.Xm.VU.3t.Wz.1A.Q9.AP.1E.V2.EK.dQ.Ps.Di.bP.Hi.FW.Kx.q4.EL.AE.aa.Q6.fY.gN.iL.wN.CZ.v7.ik.53.J9.Hv.QI.X8.TM.y1.ok.qB.Je.CB.h0.ms.ZG.cI.F2.uM.EP.lt.HO.Xg.7V.aL.VE.fr.DW.1X.G0.oM.he.pw.Ae.r2.9V.6i.Jn.G5.cK.LM.h8.SE.3c.k6.Nk.Ea.vA.VI.lW.ms.l6.S0.Cj.nJ.Jx.Eg.zP.hQ.oP.MV.xP.Y7.uw.eJ.kW.K6.7W.N1",
         vec![String::from("Tf"), String::from("Fc"), String::from("ny"), String::from("Xm"), String::from("VU"), String::from("3t"), String::from("Wz"), String::from("1A"), String::from("Q9"), String::from("AP"), String::from("1E"), String::from("V2"), String::from("EK"), String::from("dQ"), String::from("Ps"), String::from("Di"), String::from("bP"), String::from("Hi"), String::from("FW"), String::from("Kx"), String::from("q4"), String::from("EL"), String::from("AE"), String::from("aa"), String::from("Q6"), String::from("fY"), String::from("gN"), String::from("iL"), String::from("wN"), String::from("CZ"), String::from("v7"), String::from("ik"), String::from("53"), String::from("J9"), String::from("Hv"), String::from("QI"), String::from("X8"), String::from("TM"), String::from("y1"), String::from("ok"), String::from("qB"), String::from("Je"), String::from("CB"), String::from("h0"), String::from("ms"), String::from("ZG"), String::from("cI"), String::from("F2"), String::from("uM"), String::from("EP"), String::from("lt"), String::from("HO"), String::from("Xg"), String::from("7V"), String::from("aL"), String::from("VE"), String::from("fr"), String::from("DW"), String::from("1X"), String::from("G0"), String::from("oM"), String::from("he"), String::from("pw"), String::from("Ae"), String::from("r2"), String::from("9V"), String::from("6i"), String::from("Jn"), String::from("G5"), String::from("cK"), String::from("LM"), String::from("h8"), String::from("SE"), String::from("3c"), String::from("k6"), String::from("Nk"), String::from("Ea"), String::from("vA"), String::from("VI"), String::from("lW"), String::from("ms"), String::from("l6"), String::from("S0"), String::from("Cj"), String::from("nJ"), String::from("Jx"), String::from("Eg"), String::from("zP"), String::from("hQ"), String::from("oP"), String::from("MV"), String::from("xP"), String::from("Y7"), String::from("uw"), String::from("eJ"), String::from("kW"), String::from("K6"), String::from("7W"), String::from("N1")],
    );
}

#[test]
fn ac_lwr_auto_gen_test_51() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
         scheme,
         "qT.Po",
         "qT.Po.5O.n8.3E.L6.A8.3B.0C.Rl.7p.AS.9Y.gT.e4.wN.DP.vd.bM.0l.Nj.uT.Vp.jf.tD.tP.Qb.pR.Z2.lr.sP.kx.wc.U2.u4.vL.zr.xB.Ea.RY.Di.Jq.y7.aa.Ww.gY.nI.4K.C5.zI.sx.Hu.Ko.aE.Hw.rG.aX.CQ.ML.WL.VJ.Em.vL.1v.jl.Mc.tb.4v.ii.rW.bt.qV.ta.Yi.y2.nP.lA.2y.mT.0l.yk.hu.vN.tf.Qg.hz.rb.XQ.nt.61.Ax.EM.Zs.fK.eT.Kj.X9.br.hJ.uP",
         vec![String::from("5O"), String::from("n8"), String::from("3E"), String::from("L6"), String::from("A8"), String::from("3B"), String::from("0C"), String::from("Rl"), String::from("7p"), String::from("AS"), String::from("9Y"), String::from("gT"), String::from("e4"), String::from("wN"), String::from("DP"), String::from("vd"), String::from("bM"), String::from("0l"), String::from("Nj"), String::from("uT"), String::from("Vp"), String::from("jf"), String::from("tD"), String::from("tP"), String::from("Qb"), String::from("pR"), String::from("Z2"), String::from("lr"), String::from("sP"), String::from("kx"), String::from("wc"), String::from("U2"), String::from("u4"), String::from("vL"), String::from("zr"), String::from("xB"), String::from("Ea"), String::from("RY"), String::from("Di"), String::from("Jq"), String::from("y7"), String::from("aa"), String::from("Ww"), String::from("gY"), String::from("nI"), String::from("4K"), String::from("C5"), String::from("zI"), String::from("sx"), String::from("Hu"), String::from("Ko"), String::from("aE"), String::from("Hw"), String::from("rG"), String::from("aX"), String::from("CQ"), String::from("ML"), String::from("WL"), String::from("VJ"), String::from("Em"), String::from("vL"), String::from("1v"), String::from("jl"), String::from("Mc"), String::from("tb"), String::from("4v"), String::from("ii"), String::from("rW"), String::from("bt"), String::from("qV"), String::from("ta"), String::from("Yi"), String::from("y2"), String::from("nP"), String::from("lA"), String::from("2y"), String::from("mT"), String::from("0l"), String::from("yk"), String::from("hu"), String::from("vN"), String::from("tf"), String::from("Qg"), String::from("hz"), String::from("rb"), String::from("XQ"), String::from("nt"), String::from("61"), String::from("Ax"), String::from("EM"), String::from("Zs"), String::from("fK"), String::from("eT"), String::from("Kj"), String::from("X9"), String::from("br"), String::from("hJ"), String::from("uP")],
    );
}

#[test]
fn ac_lwr_auto_gen_test_52() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
         scheme,
         "95.ID.wb.cm.57.mS.it.mV.C7.gB.jp.FY.Mx.t4.oS.PK.pQ.4k.Is.XW.3r.Yc.JI.BZ.p8",
         "95.ID.wb.cm.57.mS.it.mV.C7.gB.jp.FY.Mx.t4.oS.PK.pQ.4k.Is.XW.3r.Yc.JI.BZ.p8.G9.Tx.r5.KT.Y7.Cg.w1.b6.Go.0K.Rl.Nv.0Z.4S.rg.kd.sA.lT.et.3z.L2.HU.lZ.9Z.q6.cY.5f.Hf.KO.nL.50.Vq.JF.1P.3U.9y.jg.RY.W0.No.2o.YL.DK.zB.mq.PM.ik.mb.Vo.5l.nb.l3.Ne.Uz.8z.lg.UQ.pR.we.xc.y1.ix.3w.b5.p5.OO.qP.7H.Ai.SC.0w.7Z.Jr.uf.6m",
         vec![String::from("G9"), String::from("Tx"), String::from("r5"), String::from("KT"), String::from("Y7"), String::from("Cg"), String::from("w1"), String::from("b6"), String::from("Go"), String::from("0K"), String::from("Rl"), String::from("Nv"), String::from("0Z"), String::from("4S"), String::from("rg"), String::from("kd"), String::from("sA"), String::from("lT"), String::from("et"), String::from("3z"), String::from("L2"), String::from("HU"), String::from("lZ"), String::from("9Z"), String::from("q6"), String::from("cY"), String::from("5f"), String::from("Hf"), String::from("KO"), String::from("nL"), String::from("50"), String::from("Vq"), String::from("JF"), String::from("1P"), String::from("3U"), String::from("9y"), String::from("jg"), String::from("RY"), String::from("W0"), String::from("No"), String::from("2o"), String::from("YL"), String::from("DK"), String::from("zB"), String::from("mq"), String::from("PM"), String::from("ik"), String::from("mb"), String::from("Vo"), String::from("5l"), String::from("nb"), String::from("l3"), String::from("Ne"), String::from("Uz"), String::from("8z"), String::from("lg"), String::from("UQ"), String::from("pR"), String::from("we"), String::from("xc"), String::from("y1"), String::from("ix"), String::from("3w"), String::from("b5"), String::from("p5"), String::from("OO"), String::from("qP"), String::from("7H"), String::from("Ai"), String::from("SC"), String::from("0w"), String::from("7Z"), String::from("Jr"), String::from("uf"), String::from("6m")],
    );
}

#[test]
fn ac_lwr_auto_gen_test_53() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
         scheme,
         "6q.aK.Zm.8v.rA.xQ.as.C5.5G.eL.hH.J9.yq.eZ.Ys.0i.pY.Ga.cJ.Ih.ol.l9.qJ.Ml.vg.Nw.xx.Z4.Mu.L9.9y.HT.Gv.kn.M3.Qo.uR.Vx.Rl.gI.Zm.ZJ.mw.fs.DZ.4g.dm.Ir.o2.tY",
         "6q.aK.Zm.8v.rA.xQ.as.C5.5G.eL.hH.J9.yq.eZ.Ys.0i.pY.Ga.cJ.Ih.ol.l9.qJ.Ml.vg.Nw.xx.Z4.Mu.L9.9y.HT.Gv.kn.M3.Qo.uR.Vx.Rl.gI.Zm.ZJ.mw.fs.DZ.4g.dm.Ir.o2.tY.jY.jg.HC.aj.py.Np.NO.Tc.TF.Wr.RX.U7.Vo.Cr.xh.TM.Pq.o6.VQ.3z.Z0.df.95.xJ.8W.Vg.Nm.56.G7.VP.Hx.C4.DK.o8.gx.mI.wi.We.4e.l3.He.3e.hf.2Y.jd.Pi.M0.Iu.KN.pW",
         vec![String::from("jY"), String::from("jg"), String::from("HC"), String::from("aj"), String::from("py"), String::from("Np"), String::from("NO"), String::from("Tc"), String::from("TF"), String::from("Wr"), String::from("RX"), String::from("U7"), String::from("Vo"), String::from("Cr"), String::from("xh"), String::from("TM"), String::from("Pq"), String::from("o6"), String::from("VQ"), String::from("3z"), String::from("Z0"), String::from("df"), String::from("95"), String::from("xJ"), String::from("8W"), String::from("Vg"), String::from("Nm"), String::from("56"), String::from("G7"), String::from("VP"), String::from("Hx"), String::from("C4"), String::from("DK"), String::from("o8"), String::from("gx"), String::from("mI"), String::from("wi"), String::from("We"), String::from("4e"), String::from("l3"), String::from("He"), String::from("3e"), String::from("hf"), String::from("2Y"), String::from("jd"), String::from("Pi"), String::from("M0"), String::from("Iu"), String::from("KN"), String::from("pW")],
    );
}

#[test]
fn ac_lwr_auto_gen_test_54() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
         scheme,
         "0J.SO.IW.XO.AA.n7.Sc.Un.ys.1U.BB.JR.D3.Tk.Ej.YS.Wb.YD.gd.Od.oC.Bv.3E.NS.NM.c1.aR.a8.2w.hj.mE.fT.z3.Nl.Yr.50.hk.49.75.Nb.8G.nn.8S.xR.bQ.3N.cO.0p.90.hr.50.rn.R0.kv.kW.sH.3i.5e.R3.Iw.33.Xf.1I.PC.3z.xG.4M.s9.ZL.qY.pV.qh.ix.UL.Fh",
         "0J.SO.IW.XO.AA.n7.Sc.Un.ys.1U.BB.JR.D3.Tk.Ej.YS.Wb.YD.gd.Od.oC.Bv.3E.NS.NM.c1.aR.a8.2w.hj.mE.fT.z3.Nl.Yr.50.hk.49.75.Nb.8G.nn.8S.xR.bQ.3N.cO.0p.90.hr.50.rn.R0.kv.kW.sH.3i.5e.R3.Iw.33.Xf.1I.PC.3z.xG.4M.s9.ZL.qY.pV.qh.ix.UL.Fh.N9.y4.A9.tu.0K.1U.KA.2X.5d.5Z.Bp.Zp.8Q.EU.wg.gZ.66.Aa.BB.KN.re.n4.dj.ez.7E",
         vec![String::from("N9"), String::from("y4"), String::from("A9"), String::from("tu"), String::from("0K"), String::from("1U"), String::from("KA"), String::from("2X"), String::from("5d"), String::from("5Z"), String::from("Bp"), String::from("Zp"), String::from("8Q"), String::from("EU"), String::from("wg"), String::from("gZ"), String::from("66"), String::from("Aa"), String::from("BB"), String::from("KN"), String::from("re"), String::from("n4"), String::from("dj"), String::from("ez"), String::from("7E")],
    );
}

#[test]
fn ac_lwr_auto_gen_test_55() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
         scheme,
         "QZ.SN.nO.Wv.pk.1g.RE.lM.iX.MK.h3.88.lm.d6.Nc.3H.zv.vK.yj.4T.Oh.3v.mv.I5.3o.wv.Ke.hE.T7.Mk.DV.8R.hc.xD.Od.7J.AP.wx.ri.0W.XR.UK.Vb.FQ.vc.H5.eN.b4.cs.bX.ep.wo.QP.Xm.ig.rb.Qa.pS.v3.bg.zB.Er.Vh.Zs.fA.vu.33.gh.d7.wM.4B.Fi.c0.cV.mE.N3.tE.X0.Zg.wm.SP.Jx.af.XU.qA.aV.io.et.ff.ip.9V.es.8W.vS.ek.jO.nm.BX",
         "QZ.SN.nO.Wv.pk.1g.RE.lM.iX.MK.h3.88.lm.d6.Nc.3H.zv.vK.yj.4T.Oh.3v.mv.I5.3o.wv.Ke.hE.T7.Mk.DV.8R.hc.xD.Od.7J.AP.wx.ri.0W.XR.UK.Vb.FQ.vc.H5.eN.b4.cs.bX.ep.wo.QP.Xm.ig.rb.Qa.pS.v3.bg.zB.Er.Vh.Zs.fA.vu.33.gh.d7.wM.4B.Fi.c0.cV.mE.N3.tE.X0.Zg.wm.SP.Jx.af.XU.qA.aV.io.et.ff.ip.9V.es.8W.vS.ek.jO.nm.BX.LO.Xf",
         vec![String::from("LO"), String::from("Xf")],
    );
}

#[test]
fn ac_lwr_auto_gen_test_56() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
         scheme,
         "FY.2V.Wp.wg.VZ.lT.Xx.Kp.Da.eq.sa.TQ.q3.NI.Ig.Zz.gy.rv.TM.KR.Bu.4P.6i.Fe.S3.Dm.Kr.hq.RZ.yd.LL.Fg.It.dg.0D.SK.GD.bz.P0.pA.PG.6n.UC.Qa.WE.xW.rN.n6.Yw.Rl.eg.sp.fw.5u.k3.Qm.Au.96.Wm.5l.o2.Tk.KZ.tC.lo.oz.CK.4r.YV.Q0.rw.kk.wT.v1.hv.GV.v5.HT.PH.7l.UR.CP.bf.yB.yA.3f.EM.r5.3o.Gt.EQ.aS.hX.jw.Ol.77.gO.0S.4m",
         "FY.2V.Wp.wg.VZ.lT.Xx.Kp.Da.eq.sa.TQ.q3.NI.Ig.Zz.gy.rv.TM.KR.Bu.4P.6i.Fe.S3.Dm.Kr.hq.RZ.yd.LL.Fg.It.dg.0D.SK.GD.bz.P0.pA.PG.6n.UC.Qa.WE.xW.rN.n6.Yw.Rl.eg.sp.fw.5u.k3.Qm.Au.96.Wm.5l.o2.Tk.KZ.tC.lo.oz.CK.4r.YV.Q0.rw.kk.wT.v1.hv.GV.v5.HT.PH.7l.UR.CP.bf.yB.yA.3f.EM.r5.3o.Gt.EQ.aS.hX.jw.Ol.77.gO.0S.4m.HD",
         vec![String::from("HD")],
    );
}

