import { createRouter, createWebHistory } from 'vue-router'
import Dashboard from '../views/Dashboard.vue'
import Analyzer from '../views/Analyzer.vue'
import Scanner from '../views/Scanner.vue'
import Settings from '../views/Settings.vue'

const router = createRouter({
  history: createWebHistory(),
  routes: [
    {
      path: '/',
      name: 'Dashboard',
      component: Dashboard
    },
    {
      path: '/analyzer',
      name: 'Analyzer',
      component: Analyzer
    },
    {
      path: '/scanner',
      name: 'Scanner',
      component: Scanner
    },
    {
      path: '/settings',
      name: 'Settings',
      component: Settings
    }
  ]
})

export default router

