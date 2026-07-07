/** @type {import('tailwindcss').Config} */
export default {
  content: ["./index.html", "./src/**/*.{ts,tsx}"],
  theme: {
    extend: {
      fontFamily: {
        sans: ["Inter", "ui-sans-serif", "system-ui", "Segoe UI", "sans-serif"],
      },
      colors: {
        ink: "#18221d",
        moss: "#657767",
        leaf: "#5b8f65",
        dew: "#d8eadc",
        paper: "#fbfaf4",
        linen: "#f0eadf",
        berry: "#b86972",
      },
      boxShadow: {
        pet: "0 18px 45px rgba(37, 48, 38, 0.18)",
      },
    },
  },
  plugins: [],
};
