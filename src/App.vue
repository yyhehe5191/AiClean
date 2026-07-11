<script setup lang="ts">
import Sidebar from './components/Sidebar.vue'
</script>

<template>
  <div class="flex h-screen w-screen overflow-hidden bg-background dark:bg-slate-950 transition-colors duration-500">
    <!-- 背景装饰图（增加 Fluent 质感与动态呼吸） -->
    <div class="fixed top-[-20%] left-[-10%] w-[50%] h-[50%] bg-blue-400/20 dark:bg-blue-600/10 rounded-full blur-[120px] pointer-events-none animate-blob"></div>
    <div class="fixed bottom-[-20%] right-[-10%] w-[60%] h-[60%] bg-purple-400/15 dark:bg-purple-600/10 rounded-full blur-[150px] pointer-events-none animate-blob" style="animation-delay: 2s"></div>

    <Sidebar />
    
    <main class="flex-1 p-8 overflow-y-auto relative z-10">
      <router-view v-slot="{ Component }">
        <transition name="fade" mode="out-in">
          <keep-alive>
            <component :is="Component" />
          </keep-alive>
        </transition>
      </router-view>
    </main>
  </div>
</template>

<style>
.fade-enter-active,
.fade-leave-active {
  transition: opacity 0.2s ease, transform 0.2s ease;
}

.fade-enter-from,
.fade-leave-to {
  opacity: 0;
  transform: translateY(5px);
}
</style>
