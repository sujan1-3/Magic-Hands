const shapes = {
  point: "M4 3l15 7-6 2 4 7-3 2-4-7-4 5z",
  Browser: "M12 2a10 10 0 1 0 0 20 10 10 0 1 0 0-20M2 12h20M12 2c-6 6-6 14 0 20 6-6 6-14 0-20",
  Notes:
    "M5 3h14a1 1 0 0 1 1 1v11l-6 6H5a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1M14 21v-6h6M8 8h8M8 12h5",
  Mail: "M3 5h18v14H3zM3 6l9 7 9-7",
  Files: "M2 6a2 2 0 0 1 2-2h5l3 3h8a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2zM3 10h18",
  Settings:
    "M4 7h6m4 0h6M4 17h3m4 0h9M10 7a2 2 0 1 0 4 0 2 2 0 1 0-4 0M7 17a2 2 0 1 0 4 0 2 2 0 1 0-4 0",
  play: "M6 4l13 8-13 8z",
  stop: "M5 5h14v14H5z",
  reset: "M4 11a8 8 0 1 1 2 7M4 4v7h7",
  check: "M4 12l5 5L20 6",
  arrow: "M5 12h14m-6-6 6 6-6 6",
  search: "M10.5 3a7.5 7.5 0 1 0 0 15 7.5 7.5 0 1 0 0-15M16 16l5 5",
  code: "M7 6l-5 6 5 6M17 6l5 6-5 6M14 3l-4 18",
  close: "M6 6l12 12M6 18 18 6",
  copy: "M9 9h11v12H9zM5 15H3V3h11v2",
  lock: "M5 10h14v11H5zM8 10V7a4 4 0 0 1 8 0v3M12 14v3",
  mic: "M9 5a3 3 0 0 1 6 0v7a3 3 0 0 1-6 0zM5 11a7 7 0 0 0 14 0M12 18v4m-4 0h8",
  activity: "M3 12h5l3-8 4 16 3-8h3",
};
export function Icon({ name, size = 18 }: { name: keyof typeof shapes; size?: number }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      aria-hidden="true"
      fill={name === "play" || name === "stop" ? "currentColor" : "none"}
      stroke="currentColor"
      strokeWidth="1.8"
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      <path d={shapes[name]} />
    </svg>
  );
}
