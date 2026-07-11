/** @type {import('tailwindcss').Config} */
export default {
  content: [
    "./index.html",
    "./src/**/*.{vue,js,ts,jsx,tsx}",
  ],
  theme: {
    extend: {
      colors: {
        background: '#f3f3f3',
        surface: 'rgba(255, 255, 255, 0.7)',
        'surface-hover': 'rgba(255, 255, 255, 0.9)',
        primary: '#0067c0',
        'primary-hover': '#005ea6',
      },
      backdropBlur: {
        'acrylic': '40px',
      },
      borderRadius: {
        'xl': '12px',
        '2xl': '16px',
      }
    },
  },
  plugins: [],
}
