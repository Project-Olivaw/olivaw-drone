/** The explainer, drawn in code: tilt and push back, the control chain, the rig. 21 s. */
import React from "react";
import { AbsoluteFill, Img, staticFile } from "remotion";

import { easeOut, presence, rise, seg, useT } from "../kit/motion";
import { C, FONT, H, SAFE, W } from "../kit/theme";

const Headline: React.FC<{ t: number; from: number; to: number; top: string; bottom: string; accent: string }> = ({ t, from, to, top, bottom, accent }) => (
  <div style={{ position: "absolute", left: SAFE.x, top: 300, width: 820, fontFamily: FONT, color: C.ink }}>
    <div style={{ fontSize: 88, fontWeight: 900, lineHeight: 1.04, ...rise(t, from, to) }}>{top}</div>
    <div style={{ fontSize: 88, fontWeight: 900, lineHeight: 1.04, color: accent, ...rise(t, from + 0.35, to) }}>{bottom}</div>
  </div>
);

/** Roll angle in degrees: knocked to one side every 3.5 s, then a damped return. Illustration, not the simulator. */
const rollDeg = (t: number): number => {
  const u = t % 3.5;
  const side = Math.floor(t / 3.5) % 2 === 0 ? 1 : -1;
  return side * 24 * Math.exp(-2.6 * u) * Math.cos(7.5 * u);
};

/** The drone seen from behind: an arm, two motors, two thrust arrows. */
const RearView: React.FC<{ t: number }> = ({ t }) => {
  const phi = rollDeg(t);
  const push = 34 * Math.sin((phi * Math.PI) / 180) * 3; // the low side pushes harder
  const arm = 300;
  const thrust = (x: number, len: number, col: string): React.ReactNode => (
    <g transform={`translate(${x} -38)`}>
      <line x1={0} y1={0} x2={0} y2={-len} stroke={col} strokeWidth={16} strokeLinecap="round" />
      <path d={`M -26 ${-len + 8} L 0 ${-len - 34} L 26 ${-len + 8} Z`} fill={col} />
    </g>
  );
  return (
    <g transform={`rotate(${phi})`}>
      {thrust(-arm, 150 - push, C.blue)}
      {thrust(arm, 150 + push, C.orange)}
      <rect x={-arm - 20} y={-9} width={2 * arm + 40} height={18} rx={9} fill="#1f6f54" stroke={C.ink} strokeWidth={4} />
      {[-arm, arm].map((x) => (
        <g key={x}>
          <rect x={x - 17} y={-34} width={34} height={62} rx={8} fill="#b9c0c7" stroke={C.ink} strokeWidth={4} />
          <rect x={x - 95} y={-46} width={190} height={10} rx={5} fill={C.ink} />
        </g>
      ))}
      <rect x={-62} y={-44} width={124} height={36} rx={8} fill="#3a66c4" stroke={C.ink} strokeWidth={4} />
    </g>
  );
};

const STAGES: [name: string, what: string][] = [
  ["Gyro + accel", "which way is down"],
  ["Angle", "how far off level"],
  ["Rate", "how fast to turn back"],
  ["Mixer", "a share for each motor"],
];

export const HowItWorks: React.FC = () => {
  const t = useT();
  const a = presence(t, 0, 7.5);
  const b = presence(t, 7.5, 14.5);
  const c = presence(t, 14.5, 21.5);
  const lit = Math.floor(((t - 8.4) * 2.2) % (STAGES.length + 1));
  return (
    <AbsoluteFill style={{ background: C.mist }}>
      {/* 1: tilt, and the low side pushes back */}
      <svg width={W} height={H} style={{ position: "absolute", opacity: a }}>
        <line x1={1010} y1={620} x2={1790} y2={620} stroke={C.gray} strokeWidth={5} strokeDasharray="4 18" strokeLinecap="round" />
        <g transform="translate(1400 620)"><RearView t={t} /></g>
      </svg>
      <Headline t={t} from={0.3} to={7.5} top="It tips one way" bottom="the low side pushes" accent={C.orange} />
      {/* 2: the chain, 500 times a second */}
      <div style={{ position: "absolute", right: SAFE.x, top: 190, width: 760, opacity: b, fontFamily: FONT }}>
        {STAGES.map(([name, what], i) => {
          const on = t > 8.4 && lit === i;
          return (
            <div key={name} style={{ height: 156, boxSizing: "border-box", lineHeight: 1.15, marginBottom: 24, borderRadius: 24, background: on ? C.blue : C.paper, color: on ? C.paper : C.ink, border: `4px solid ${C.blue}`, padding: "16px 36px", opacity: easeOut(seg(t, 7.7 + i * 0.25, 8.1 + i * 0.25)) }}>
              <div style={{ fontSize: 52, fontWeight: 900 }}>{name}</div>
              <div style={{ fontSize: 36, fontWeight: 600, opacity: 0.8 }}>{what}</div>
            </div>
          );
        })}
      </div>
      <Headline t={t} from={7.7} to={14.5} top="Four small steps" bottom="500 times a second" accent={C.blue} />
      {/* 3: the rig */}
      <div style={{ position: "absolute", right: SAFE.x, top: 200, width: 860, height: 660, background: C.paper, borderRadius: 28, border: `4px solid ${C.red}`, display: "flex", alignItems: "center", justifyContent: "center", opacity: c, transform: `scale(${0.94 + 0.06 * seg(t, 14.5, 15.1)})` }}>
        <Img src={staticFile("manual/d3.png")} style={{ maxWidth: "92%", maxHeight: "90%" }} />
      </div>
      <Headline t={t} from={14.7} to={21.5} top="New code never" bottom="flies free first" accent={C.red} />
    </AbsoluteFill>
  );
};
