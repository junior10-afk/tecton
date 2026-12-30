import React from "react";

export function TectonMark({ size = 18 }: { size?: number }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 32 32"
      fill="none"
      aria-hidden="true"
    >
      <polygon
        points="6,2 26,2 30,6 30,26 26,30 6,30 2,26 2,6"
        fill="var(--ground)"
        stroke="var(--gold)"
        strokeWidth="2"
      />
      <path
        d="M8 10 H24"
        stroke="var(--fg)"
        strokeWidth="2.8"
        strokeLinecap="square"
      />
      <path
        d="M16 10 V24"
        stroke="var(--fg)"
        strokeWidth="2.8"
        strokeLinecap="square"
      />
      <rect x="20" y="20" width="4" height="4" fill="var(--gold)" />
    </svg>
  );
}

export function Switch({
  checked,
  onChange,
  label,
}: {
  checked: boolean;
  onChange: (next: boolean) => void;
  label?: string;
}) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      className={`ry-switch ${checked ? "on" : ""}`}
      onClick={() => onChange(!checked)}
    >
      <span className="ry-switch-knob" />
    </button>
  );
}

export function SectionHead({
  index,
  title,
  tag,
  showTag,
  right,
}: {
  index: string;
  title: string;
  tag?: string;
  showTag?: boolean;
  right?: React.ReactNode;
}) {
  return (
    <div>
      <div className="ry-section-head">
        <div style={{ display: "flex", alignItems: "baseline", gap: 10 }}>
          <span
            className="ry-mono"
            style={{ fontSize: 11, color: "var(--gold-ink)", fontWeight: 600 }}
          >
            {index}
          </span>
          <span style={{ fontSize: 15, fontWeight: 600, letterSpacing: "-0.01em" }}>
            {title}
          </span>
          {showTag && tag && (
            <span className="ry-mono" style={{ fontSize: 10.5, color: "var(--fg3)", letterSpacing: "0.08em", textTransform: "uppercase" }}>
              {tag}
            </span>
          )}
        </div>
        {right}
      </div>
    </div>
  );
}

export function SettingRow({
  title,
  description,
  control,
}: {
  title: string;
  description?: string;
  control: React.ReactNode;
}) {
  return (
    <div className="ry-setting-row">
      <div style={{ minWidth: 0 }}>
        <div style={{ fontSize: 13, fontWeight: 500, color: "var(--fg)" }}>
          {title}
        </div>
        {description && (
          <div style={{ fontSize: 11.5, color: "var(--fg3)", marginTop: 2 }}>
            {description}
          </div>
        )}
      </div>
      <div style={{ flexShrink: 0 }}>{control}</div>
    </div>
  );
}

export function SegmentedControl<T extends string>({
  value,
  options,
  onChange,
}: {
  value: T;
  options: { value: T; label: string }[];
  onChange: (next: T) => void;
}) {
  return (
    <div
      style={{
        display: "inline-flex",
        gap: 4,
        padding: 3,
        background: "var(--stone1)",
        border: "1px solid var(--vein)",
        borderRadius: "var(--radius-control)",
      }}
    >
      {options.map((opt) => {
        const active = opt.value === value;
        return (
          <button
            key={opt.value}
            type="button"
            className={`ry-plaque ${active ? "gold" : "quiet"}`}
            style={{
              padding: "5px 11px",
              fontSize: 11.5,
            }}
            onClick={() => onChange(opt.value)}
          >
            {opt.label}
          </button>
        );
      })}
    </div>
  );
}
