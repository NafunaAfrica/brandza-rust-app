/** @type {import('tailwindcss').Config} */
module.exports = {
  // Tailwind scans the Rust source for class names used inside Maud's html! macro.
  content: ["./src/**/*.rs"],
  theme: {
    extend: {
      colors: {
        brand: {
          green: "#1B5E3F",
          greendark: "#123F2A",
          gold: "#D4AF37",
          golddark: "#B8942A",
          ivory: "#F7F3E9",
          ink: "#1A1A17",
        },
        bead: {
          red: "#C1272D",
          blue: "#0057B7",
          orange: "#F7941D",
          green: "#009A44",
        },
      },
      fontFamily: {
        serif: ["Georgia", "Cambria", "Times New Roman", "serif"],
        sans: ["system-ui", "-apple-system", "Segoe UI", "Roboto", "Helvetica", "Arial", "sans-serif"],
      },
    },
  },
  plugins: [],
};
