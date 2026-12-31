import React from "react";
import { AlertCircle, CheckCircle2, Info } from "lucide-react";

export type OsStyle = "fluent" | "apple" | "adwaita";
export type ThemeMode = "system" | "light" | "dark";

/** Crisp geometric LocalMorph mark (replaces generic AI Sparkles icon). */
export const BrandMark: React.FC<{ size?: number }> = ({ size = 24 }) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 32 32"
    fill="none"
    xmlns="http://www.w3.org/2000/svg"
    aria-hidden="true"
    className="shrink-0"
  >
    <rect
      x="2"
      y="2"
      width="28"
      height="28"
      rx="7"
      fill="var(--accent)"
    />
    {/* Layered document -> media transform geometry */}
    <rect
      x="7"
      y="7.5"
      width="11"
      height="13.5"
      rx="2"
      fill="var(--accent-fg)"
      fillOpacity="0.35"
    />
    <rect
      x="13.5"
      y="11"
      width="11.5"
      height="13.5"
      rx="2.2"
      fill="var(--accent-fg)"
    />
    <path
      d="M16 21.5L18.7 18.2L20.7 20.3L22.2 18.6L23.5 21.5H16Z"
      fill="var(--accent)"
    />
    <circle cx="17.8" cy="15" r="1.25" fill="var(--accent)" />
  </svg>
);

interface NativeToggleProps {
  checked: boolean;
  onChange: (next: boolean) => void;
  osStyle: OsStyle;
  label?: string;
}

/** Authentic Fluent 2 ToggleSwitch (Windows) & Apple Switch (macOS). */
export const NativeToggle: React.FC<NativeToggleProps> = ({
  checked,
  onChange,
  osStyle,
  label,
}) => {
  const isApple = osStyle === "apple";
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      onClick={() => onChange(!checked)}
      className="relative inline-flex shrink-0 cursor-pointer items-center rounded-full transition-colors duration-150 focus:outline-none"
      style={{
        width: isApple ? 34 : 40,
        height: isApple ? 19 : 20,
        backgroundColor: checked
          ? "var(--accent)"
          : isApple
            ? "var(--border-control-bottom)"
            : "transparent",
        border: checked
          ? "1px solid var(--accent)"
          : isApple
            ? "1px solid transparent"
            : "1px solid var(--text-tertiary)",
      }}
    >
      <span
        className="inline-block rounded-full transition-transform duration-150"
        style={{
          width: isApple ? 15 : 12,
          height: isApple ? 15 : 12,
          backgroundColor: checked
            ? isApple
              ? "#ffffff"
              : "var(--accent-fg)"
            : isApple
              ? "#ffffff"
              : "var(--text-secondary)",
          boxShadow: isApple ? "0 1px 2.5px rgba(0,0,0,0.26)" : "none",
          transform: checked
            ? `translateX(${isApple ? 16 : 23}px)`
            : `translateX(${isApple ? 2 : 3}px)`,
        }}
      />
    </button>
  );
};

interface SegmentedOption<T extends string | number> {
  value: T;
  label: string;
}

interface NativeSegmentedProps<T extends string | number> {
  options: SegmentedOption<T>[];
  value: T;
  onChange: (value: T) => void;
  fullWidth?: boolean;
}

export function NativeSegmented<T extends string | number>({
  options,
  value,
  onChange,
  fullWidth = false,
}: NativeSegmentedProps<T>) {
  return (
    <div
      className={`inline-flex items-center p-[2px] ${fullWidth ? "w-full" : ""}`}
      style={{
        backgroundColor: "var(--bg-subtle)",
        borderRadius: "var(--radius-control)",
        border: "1px solid var(--border-divider)",
      }}
    >
      {options.map((opt) => {
        const active = opt.value === value;
        return (
          <button
            key={String(opt.value)}
            type="button"
            onClick={() => onChange(opt.value)}
            className={`${
              fullWidth ? "flex-1" : ""
            } cursor-pointer px-2.5 py-1 text-[12px] transition-all`}
            style={{
              borderRadius: "calc(var(--radius-control) - 1px)",
              backgroundColor: active ? "var(--bg-card)" : "transparent",
              color: active ? "var(--text-primary)" : "var(--text-secondary)",
              fontWeight: active ? 600 : 400,
              boxShadow: active ? "var(--shadow-card)" : "none",
            }}
          >
            {opt.label}
          </button>
        );
      })}
    </div>
  );
}

interface NativeInfoBarProps {
  tone: "success" | "warning" | "danger" | "info";
  title: string;
  subtitle?: React.ReactNode;
  action?: React.ReactNode;
  children?: React.ReactNode;
}

/** Authentic Fluent 2 InfoBar / macOS Inline Banner. */
export const NativeInfoBar: React.FC<NativeInfoBarProps> = ({
  tone,
  title,
  subtitle,
  action,
  children,
}) => {
  const palette = {
    success: {
      bg: "var(--success-bg)",
      fg: "var(--success-fg)",
      border: "var(--success-border)",
      icon: <CheckCircle2 className="h-4 w-4 shrink-0" />,
    },
    warning: {
      bg: "var(--warning-bg)",
      fg: "var(--warning-fg)",
      border: "var(--warning-border)",
      icon: <AlertCircle className="h-4 w-4 shrink-0" />,
    },
    danger: {
      bg: "var(--danger-bg)",
      fg: "var(--danger-fg)",
      border: "var(--danger-border)",
      icon: <AlertCircle className="h-4 w-4 shrink-0" />,
    },
    info: {
      bg: "var(--accent-subtle)",
      fg: "var(--accent)",
      border: "var(--accent-border)",
      icon: <Info className="h-4 w-4 shrink-0" />,
    },
  }[tone];

  return (
    <div
      className="px-3.5 py-2.5"
      style={{
        backgroundColor: palette.bg,
        border: `1px solid ${palette.border}`,
        borderRadius: "var(--radius-card)",
      }}
    >
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-start gap-2.5">
          <span className="mt-0.5" style={{ color: palette.fg }}>
            {palette.icon}
          </span>
          <div>
            <div className="text-[13px] font-semibold">{title}</div>
            {subtitle && (
              <div className="mt-0.5 text-[12px]" style={{ color: "var(--text-secondary)" }}>
                {subtitle}
              </div>
            )}
          </div>
        </div>
        {action && <div>{action}</div>}
      </div>
      {children}
    </div>
  );
};
