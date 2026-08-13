import { createRouter, createWebHashHistory } from 'vue-router'
import UnlockPage from '../pages/UnlockPage.vue'
import AccountsPage from '../pages/AccountsPage.vue'
import ExportPage from '../pages/ExportPage.vue'
import SettingsPage from '../pages/SettingsPage.vue'

export const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    { path: '/', redirect: '/accounts' },
    { path: '/unlock', component: UnlockPage },
    { path: '/accounts', component: AccountsPage },
    { path: '/export', component: ExportPage },
    { path: '/settings', component: SettingsPage },
    { path: '/:pathMatch(.*)*', redirect: '/accounts' }
  ]
})
