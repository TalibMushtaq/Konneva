package dev.konneva.android

import android.animation.ValueAnimator
import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.DashPathEffect
import android.graphics.Paint
import android.graphics.Path
import android.graphics.RectF
import android.util.AttributeSet
import android.view.View
import android.view.animation.LinearInterpolator
import androidx.core.content.ContextCompat
import kotlin.math.PI
import kotlin.math.sin

/**
 * Small, dependency-free connection diagram for the status card. Only one
 * ValueAnimator runs while the view is attached and the state is active, so it
 * stays cheap when the activity is in the background.
 */
class ConnectionView @JvmOverloads constructor(
    context: Context,
    attrs: AttributeSet? = null,
    defStyleAttr: Int = 0,
) : View(context, attrs, defStyleAttr) {
    private val density = resources.displayMetrics.density
    private var phase = Phase.OFF
    private var progress = 0.55f
    private var animator: ValueAnimator? = null

    private val accent = ContextCompat.getColor(context, R.color.green)
    private val busy = ContextCompat.getColor(context, R.color.teal)
    private val danger = ContextCompat.getColor(context, R.color.danger)
    private val warning = ContextCompat.getColor(context, R.color.warning)
    private val muted = ContextCompat.getColor(context, R.color.muted)
    private val ink = ContextCompat.getColor(context, R.color.ink)
    private val paper = ContextCompat.getColor(context, R.color.paper)

    private val linePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeWidth = dp(2.5f)
        strokeCap = Paint.Cap.ROUND
    }
    private val nodePaint = Paint(Paint.ANTI_ALIAS_FLAG)
    private val iconPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeWidth = dp(1.8f)
        strokeCap = Paint.Cap.ROUND
        strokeJoin = Paint.Join.ROUND
    }
    private val textPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        textAlign = Paint.Align.CENTER
        textSize = dp(10.5f)
    }
    private val dotPaint = Paint(Paint.ANTI_ALIAS_FLAG)

    private val labels = arrayOf("This PC", "Wi-Fi", "Firewall", "Internet")
    private val path = Path()

    init {
        setLayerType(LAYER_TYPE_SOFTWARE, null)
    }

    fun setPhase(next: Phase) {
        if (phase == next) return
        phase = next
        updateAnimator()
        invalidate()
    }

    override fun onAttachedToWindow() {
        super.onAttachedToWindow()
        updateAnimator()
    }

    override fun onDetachedFromWindow() {
        stopAnimator()
        super.onDetachedFromWindow()
    }

    override fun onVisibilityChanged(changedView: View, visibility: Int) {
        super.onVisibilityChanged(changedView, visibility)
        if (visibility == VISIBLE && isAttachedToWindow) updateAnimator() else stopAnimator()
    }

    private fun updateAnimator() {
        stopAnimator()
        if (!isAttachedToWindow || !ValueAnimator.areAnimatorsEnabled()) {
            progress = 0.55f
            invalidate()
            return
        }
        if (phase !in setOf(Phase.CONNECTED, Phase.BUSY, Phase.AUTH)) {
            progress = 0.55f
            invalidate()
            return
        }

        animator = ValueAnimator.ofFloat(0f, 1f).apply {
            duration = 2_400L
            repeatCount = ValueAnimator.INFINITE
            interpolator = LinearInterpolator()
            addUpdateListener {
                progress = it.animatedValue as Float
                invalidate()
            }
            start()
        }
    }

    private fun stopAnimator() {
        animator?.cancel()
        animator = null
    }

    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        if (width == 0 || height == 0) return

        val left = dp(12f)
        val right = width - dp(12f)
        val y = dp(48f)
        val radius = dp(16f)
        val xs = floatArrayOf(
            left + dp(8f),
            left + (right - left) * 0.36f,
            left + (right - left) * 0.64f,
            right - dp(8f),
        )

        val active = when (phase) {
            Phase.CONNECTED -> setOf(0, 1, 2, 3)
            Phase.BUSY, Phase.AUTH -> setOf(0, 1, 2)
            Phase.ERROR -> setOf(0, 1)
            Phase.OFF -> setOf(0)
            Phase.LOCK -> emptySet()
        }
        val color = when (phase) {
            Phase.ERROR -> danger
            Phase.LOCK -> warning
            Phase.BUSY -> busy
            Phase.AUTH -> warning
            Phase.OFF -> muted
            Phase.CONNECTED -> accent
        }

        linePaint.color = color
        linePaint.alpha = if (phase == Phase.OFF) 120 else 255
        nodePaint.color = color
        iconPaint.color = color
        textPaint.color = muted
        dotPaint.color = color

        drawLinks(canvas, xs, y, radius, color)
        drawMovingDots(canvas, xs, y, radius)
        for (index in xs.indices) {
            drawNode(canvas, xs[index], y, radius, index, index in active)
            canvas.drawText(labels[index], xs[index], y + radius + dp(27f), textPaint)
        }

        if (phase == Phase.BUSY || phase == Phase.AUTH) {
            val pulse = (sin(progress * 2 * PI).toFloat() + 1f) / 2f
            nodePaint.style = Paint.Style.STROKE
            nodePaint.strokeWidth = dp(2f)
            nodePaint.color = color
            nodePaint.alpha = ((1f - pulse) * 150).toInt()
            canvas.drawCircle(xs[2], y, radius + dp(8f) + pulse * dp(10f), nodePaint)
            nodePaint.alpha = 255
            nodePaint.style = Paint.Style.FILL
        }
    }

    private fun drawLinks(
        canvas: Canvas,
        xs: FloatArray,
        y: Float,
        radius: Float,
        color: Int,
    ) {
        path.reset()
        for (index in 0 until xs.size - 1) {
            val start = xs[index] + radius + dp(4f)
            val end = xs[index + 1] - radius - dp(4f)
            if (end > start) {
                path.moveTo(start, y)
                path.lineTo(end, y)
            }
        }

        linePaint.color = color
        linePaint.pathEffect = if (phase == Phase.CONNECTED || phase == Phase.BUSY || phase == Phase.AUTH) {
            DashPathEffect(floatArrayOf(dp(2f), dp(6f)), -progress * dp(16f))
        } else {
            DashPathEffect(floatArrayOf(dp(2f), dp(7f)), 0f)
        }
        canvas.drawPath(path, linePaint)
        linePaint.pathEffect = null
    }

    private fun drawMovingDots(canvas: Canvas, xs: FloatArray, y: Float, radius: Float) {
        if (phase !in setOf(Phase.CONNECTED, Phase.BUSY, Phase.AUTH)) return
        val endX = if (phase == Phase.CONNECTED) xs[3] else xs[2]
        val startX = xs[0]
        val usable = endX - startX
        if (usable <= 0) return

        val fractions = if (phase == Phase.CONNECTED) {
            floatArrayOf(progress, (progress + 0.5f) % 1f)
        } else {
            floatArrayOf(progress)
        }
        dotPaint.color = if (phase == Phase.CONNECTED) accent else busy
        for (fraction in fractions) {
            val x = startX + usable * fraction
            canvas.drawCircle(x, y, dp(3.5f), dotPaint)
        }
    }

    private fun drawNode(
        canvas: Canvas,
        x: Float,
        y: Float,
        radius: Float,
        index: Int,
        lit: Boolean,
    ) {
        val fill = when {
            lit -> if (phase == Phase.ERROR) danger else if (phase == Phase.AUTH) warning else accent
            else -> Color.TRANSPARENT
        }
        val stroke = when {
            lit -> fill
            phase == Phase.LOCK -> warning
            else -> muted
        }

        nodePaint.style = Paint.Style.FILL
        nodePaint.color = fill
        if (lit) canvas.drawCircle(x, y, radius, nodePaint)

        nodePaint.style = Paint.Style.STROKE
        nodePaint.strokeWidth = dp(1.6f)
        nodePaint.color = stroke
        nodePaint.alpha = if (lit) 0 else 180
        if (!lit) canvas.drawCircle(x, y, radius, nodePaint)
        nodePaint.alpha = 255
        nodePaint.style = Paint.Style.FILL

        iconPaint.color = if (lit) paper else muted
        canvas.save()
        canvas.translate(x, y)
        when (index) {
            0 -> drawPc(canvas)
            1 -> drawWifi(canvas)
            2 -> drawFirewall(canvas)
            else -> drawGlobe(canvas)
        }
        canvas.restore()
    }

    private fun drawPc(canvas: Canvas) {
        val screen = RectF(-dp(8f), -dp(7f), dp(8f), dp(3f))
        canvas.drawRoundRect(screen, dp(1.8f), dp(1.8f), iconPaint)
        canvas.drawLine(-dp(3f), dp(6f), dp(3f), dp(6f), iconPaint)
        canvas.drawLine(0f, dp(3f), 0f, dp(6f), iconPaint)
    }

    private fun drawWifi(canvas: Canvas) {
        iconPaint.color = iconPaint.color
        canvas.drawArc(RectF(-dp(9f), -dp(7f), dp(9f), dp(5f)), 215f, 110f, false, iconPaint)
        canvas.drawArc(RectF(-dp(5f), -dp(3f), dp(5f), dp(4f)), 215f, 110f, false, iconPaint)
        canvas.drawCircle(0f, dp(5f), dp(1.2f), nodePaint.apply { color = iconPaint.color })
        nodePaint.style = Paint.Style.FILL
    }

    private fun drawFirewall(canvas: Canvas) {
        val plug = RectF(-dp(6f), -dp(3f), dp(6f), dp(3f))
        iconPaint.style = Paint.Style.FILL
        canvas.drawRoundRect(plug, dp(1.2f), dp(1.2f), iconPaint)
        iconPaint.style = Paint.Style.STROKE
        canvas.drawLine(-dp(3f), -dp(3f), -dp(3f), -dp(7f), iconPaint)
        canvas.drawLine(dp(3f), -dp(3f), dp(3f), -dp(7f), iconPaint)
        canvas.drawLine(0f, dp(3f), 0f, dp(8f), iconPaint)
    }

    private fun drawGlobe(canvas: Canvas) {
        canvas.drawCircle(0f, 0f, dp(7f), iconPaint)
        canvas.drawLine(-dp(7f), 0f, dp(7f), 0f, iconPaint)
        canvas.drawOval(RectF(-dp(3.5f), -dp(7f), dp(3.5f), dp(7f)), iconPaint)
    }

    private fun dp(value: Float): Float = value * density
}
