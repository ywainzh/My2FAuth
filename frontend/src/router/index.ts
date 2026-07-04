import { createRouter, createWebHashHistory } from 'vue-router'
import UnlockPage from '../pages/UnlockPage.vue'
import AccountsPage from '../pages/AccountsPage.vue'
import ImportPage from '../pages/ImportPage.vue'
import ExportPage from '../pages/ExportPage.vue'
import GroupsPage from '../pages/GroupsPage.vue'
import SettingsPage from '../pages/SettingsPage.vue'

export const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    { path: '/', redirect: '/accounts' },
    { path: '/unlock', component: UnlockPage },
    { path: '/accounts', component: AccountsPage },
    { path: '/import', component: ImportPage },
    { path: '/export', component: ExportPage },
    { path: '/groups', component: GroupsPage },
    { path: '/settings', component: SettingsPage }
  ]
})
