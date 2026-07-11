import { ref, watchEffect } from 'vue'

const THEME_KEY = 'any-clean-theme'

// Initialize from localStorage or system preference
const getInitialTheme = (): boolean => {
  const saved = localStorage.getItem(THEME_KEY)
  if (saved) {
    return saved === 'dark'
  }
  return window.matchMedia && window.matchMedia('(prefers-color-scheme: dark)').matches
}

// Global state
export const isDark = ref(getInitialTheme())

// Toggle function
export const toggleDark = () => {
  isDark.value = !isDark.value
}

// Sync with DOM and localStorage
watchEffect(() => {
  if (isDark.value) {
    document.documentElement.classList.add('dark')
    localStorage.setItem(THEME_KEY, 'dark')
  } else {
    document.documentElement.classList.remove('dark')
    localStorage.setItem(THEME_KEY, 'light')
  }
})
