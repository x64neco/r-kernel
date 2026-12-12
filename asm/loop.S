    .section .text
    .global loop_count
    .type loop_count, @function

# 関数シグネチャ: u64 loop_count(u64 limit)
# a0 = limit (引数), a0 = 戻り値（呼び出し時と同じレジスタ）

loop_count:
    li      t0, 0           # カウンタ = 0
    mv      t1, a0          

1:
    addi    t0, t0, 1       # カウンタ++
    blt     t0, t1, 1b      # t0 < t1 ならループ

    mv      a0, t0          # 戻り値を a0 にセット
    ret                     # 呼び出し元へ

