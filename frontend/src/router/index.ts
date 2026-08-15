import { createRouter, createWebHashHistory } from 'vue-router'
import UnlockPage from '../pages/UnlockPage.vue'
import AccountsPage from '../pages/AccountsPage.vue'
import AccountManagementPage from '../pages/AccountManagementPage.vue'
import SettingsPage from '../pages/SettingsPage.vue'

export const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    { path: '/', redirect: '/accounts' },
    { path: '/unlock', component: UnlockPage },
    { path: '/accounts', component: AccountsPage },
    { path: '/manage', component: AccountManagementPage },
    { path: '/export', redirect: '/manage' },
    { path: '/settings', component: SettingsPage },
    { path: '/:pathMatch(.*)*', redirect: '/accounts' }
  ]
})
