/** @type {import('tailwindcss').Config} */
export default {
  darkMode: 'class',
  content: [
    "./index.html",
    "./src/**/*.{vue,js,ts,jsx,tsx}",
  ],
  theme: {
    extend: {
      fontFamily: {
        sans: ['Inter', 'system-ui', '-apple-system', 'BlinkMacSystemFont', 'Segoe UI', 'Roboto', 'Helvetica Neue', 'Arial', 'Microsoft YaHei', 'sans-serif'],
      },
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
      },
      keyframes: {
        blob: {
          '0%': { transform: 'translate(0px, 0px) scale(1)' },
          '33%': { transform: 'translate(30px, -50px) scale(1.1)' },
          '66%': { transform: 'translate(-20px, 20px) scale(0.9)' },
          '100%': { transform: 'translate(0px, 0px) scale(1)' },
        }
      },
      animation: {
        blob: 'blob 15s infinite alternate ease-in-out',
      }
    },
  },
  plugins: [],
}
