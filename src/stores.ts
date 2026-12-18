import { create } from "zustand";
import { persist } from "zustand/middleware";

type TerminalState = {
  selected: string; timeframe: string; chartType: string; theme: "dark" | "light"; panel: string;
  setSelected: (value: string) => void; setTimeframe: (value: string) => void; setChartType: (value: string) => void;
  setTheme: (value: "dark" | "light") => void; setPanel: (value: string) => void;
};

export const useTerminalStore = create<TerminalState>()(persist((set) => ({
  selected: "EURUSD", timeframe: "M15", chartType: "candle", theme: "dark", panel: "Market Watch",
  setSelected: (selected) => set({ selected }), setTimeframe: (timeframe) => set({ timeframe }),
  setChartType: (chartType) => set({ chartType }), setTheme: (theme) => set({ theme }), setPanel: (panel) => set({ panel }),
}), { name: "atlas-terminal-layout", partialize: ({ selected, timeframe, chartType, theme, panel }) => ({ selected, timeframe, chartType, theme, panel }) }));
