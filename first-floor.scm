#!/usr/bin/env gimp-script-fu-interpreter-3.0
;!#

;; ============================================================
;; GIMP SCRIPT-FU — BUILDING OUTLINE + WAREHOUSE PATHS
;;
;; All geometry is defined in a 1080 x 1080 reference system.
;; Coordinates, line widths, shelves, corridors, and the
;; spectator marker automatically scale to IMAGE-WIDTH and
;; IMAGE-HEIGHT.
;;
;; Change IMAGE-WIDTH and IMAGE-HEIGHT to resize everything.
;; ============================================================


;; ============================================================
;; CONFIGURATION
;; ============================================================

(define IMAGE-WIDTH  2080)
(define IMAGE-HEIGHT 2080)

;; Reference/design dimensions.
(define BASE-WIDTH  1080.0)
(define BASE-HEIGHT 1080.0)


;; ============================================================
;; COLORS
;; ============================================================

;; Warehouse boundary and evacuation paths.
(define GREEN-R 0)
(define GREEN-G 160)
(define GREEN-B 80)

;; Building and elevator outlines.
(define BLACK-R 0)
(define BLACK-G 0)
(define BLACK-B 0)

;; Spectator marker / "Είστε Εδώ".
(define BLUE-R 0)
(define BLUE-G 70)
(define BLUE-B 180)

;; Shelf default color.
(define PURPLE-R 128)
(define PURPLE-G 0)
(define PURPLE-B 128)


;; ============================================================
;; BASE SIZES
;; ============================================================

;; Reference line width in the 1080 x 1080 design.
(define BASE-LINE-WIDTH 10.0)

;; Spectator marker radius in the 1080 x 1080 design.
(define BASE-SPECTATOR-RADIUS 12.0)


;; ============================================================
;; SCALE FUNCTIONS
;; ============================================================

;; Horizontal and vertical coordinate scaling.
(define (scale-x)
  (/ IMAGE-WIDTH BASE-WIDTH))

(define (scale-y)
  (/ IMAGE-HEIGHT BASE-HEIGHT))

;; Uniform scale for sizes that should retain their proportions.
;; This prevents circles and corridor widths from stretching on
;; non-square images.
(define (scale-uniform)
  (min (scale-x) (scale-y)))


;; ============================================================
;; COORDINATE / SIZE TRANSFORMATION
;; ============================================================

;; Reference X coordinate -> actual image X coordinate.
(define (px x)
  (* x (scale-x)))

;; Reference Y coordinate -> actual image Y coordinate.
(define (py y)
  (* y (scale-y)))

;; Reference size -> actual image size.
(define (psize value)
  (* value (scale-uniform)))

;; Actual line width.
(define (line-width-pixels)
  (psize BASE-LINE-WIDTH))


;; ============================================================
;; FLOOR PLAN GEOMETRY
;;
;; Coordinates are in the 1080 x 1080 reference system.
;; ============================================================


;; ------------------------------------------------------------
;; Main building outline
;; ------------------------------------------------------------

(define BUILDING-OUTLINE
  (list
    ;; A -> B
    (list 80.0 140.0 400.0 140.0)

    ;; B -> C
    (list 400.0 140.0 400.0 420.0)

    ;; C -> D
    (list 400.0 420.0 340.0 420.0)

    ;; G -> H
    (list 150.0 420.0 80.0 420.0)

    ;; I -> A
    (list 80.0 420.0 80.0 140.0)
  ))


;; ------------------------------------------------------------
;; Warehouse green boundary
;; Y spans 420 to 510 in reference coordinates.
;; ------------------------------------------------------------

(define WAREHOUSE-SEGMENTS
  (list
    ;; D -> E
    (list 340.0 420.0 340.0 510.0)

    ;; E -> F
    (list 340.0 510.0 150.0 510.0)

    ;; F -> G
    (list 150.0 510.0 150.0 420.0)
  ))


;; ============================================================
;; WAREHOUSE EVACUATION PATH CONFIGURATION
;; ============================================================

;; Corridor width in reference coordinates.
(define WAREHOUSE-PATH-WIDTH 16.0)

;; Main horizontal corridor.
(define PATH-MAIN-Y 490.0)
(define PATH-MAIN-X1 165.0)
(define PATH-MAIN-X2 330.0)

;; Left vertical feeder.
(define PATH-LEFT-X 173.0)

;; Right vertical corridor.
(define PATH-RIGHT-X 322.0)

;; Bottom-center exit branch.
(define PATH-BOTTOM-X 240.0)


;; ============================================================
;; TWO ELEVATORS
;; ============================================================

;; Elevator center positions in reference coordinates.
(define ELEVATOR-CENTER-1-X 280.0)
(define ELEVATOR-CENTER-2-X 300.0)
(define ELEVATOR-CENTER-Y   435.0)

;; Elevator half dimensions in reference coordinates.
(define ELEVATOR-HALF-WIDTH  7.0)
(define ELEVATOR-HALF-HEIGHT 12.5)


;; ============================================================
;; SHELF DATATYPES
;; ============================================================

;; SHELF:
;;   (x1 y1 x2 y2 side-count color segments)
;;
;; side-count = 1 for one-sided, 2 for two-sided.
;;
;; SHELF-SEGMENT:
;;   (start-offset length depth color)
;;
;; start-offset and length are measured along the shelf line.
;; For the vertical shelf below, offset 0 starts at the top.
;; A segment is drawn on the right side; for a two-sided shelf,
;; the same segment is mirrored to the left side.

(define (make-shelf x1 y1 x2 y2 side-count color segments)
  (list x1 y1 x2 y2 side-count color segments))

(define (shelf-x1 s)         (list-ref s 0))
(define (shelf-y1 s)         (list-ref s 1))
(define (shelf-x2 s)         (list-ref s 2))
(define (shelf-y2 s)         (list-ref s 3))
(define (shelf-side-count s) (list-ref s 4))
(define (shelf-color s)      (list-ref s 5))
(define (shelf-segments s)   (list-ref s 6))

(define (make-shelf-segment start-offset length depth color)
  (list start-offset length depth color))

(define (shelf-segment-start s)  (list-ref s 0))
(define (shelf-segment-length s) (list-ref s 1))
(define (shelf-segment-depth s)  (list-ref s 2))
(define (shelf-segment-color s)  (list-ref s 3))


;; ============================================================
;; COLOR HELPERS
;; ============================================================

(define (make-line-color r g b)
  (list r g b))

(define (line-color-r c)
  (list-ref c 0))

(define (line-color-g c)
  (list-ref c 1))

(define (line-color-b c)
  (list-ref c 2))


;; ============================================================
;; ELEVATOR OUTLINES
;; ============================================================

(define ELEVATOR-SEGMENTS
  (list
    ;; --------------------------------------------------------
    ;; Elevator 1 - left
    ;; --------------------------------------------------------

    ;; Top
    (list
      (- ELEVATOR-CENTER-1-X ELEVATOR-HALF-WIDTH)
      (- ELEVATOR-CENTER-Y ELEVATOR-HALF-HEIGHT)
      (+ ELEVATOR-CENTER-1-X ELEVATOR-HALF-WIDTH)
      (- ELEVATOR-CENTER-Y ELEVATOR-HALF-HEIGHT))

    ;; Right
    (list
      (+ ELEVATOR-CENTER-1-X ELEVATOR-HALF-WIDTH)
      (- ELEVATOR-CENTER-Y ELEVATOR-HALF-HEIGHT)
      (+ ELEVATOR-CENTER-1-X ELEVATOR-HALF-WIDTH)
      (+ ELEVATOR-CENTER-Y ELEVATOR-HALF-HEIGHT))

    ;; Bottom
    (list
      (+ ELEVATOR-CENTER-1-X ELEVATOR-HALF-WIDTH)
      (+ ELEVATOR-CENTER-Y ELEVATOR-HALF-HEIGHT)
      (- ELEVATOR-CENTER-1-X ELEVATOR-HALF-WIDTH)
      (+ ELEVATOR-CENTER-Y ELEVATOR-HALF-HEIGHT))

    ;; Left
    (list
      (- ELEVATOR-CENTER-1-X ELEVATOR-HALF-WIDTH)
      (+ ELEVATOR-CENTER-Y ELEVATOR-HALF-HEIGHT)
      (- ELEVATOR-CENTER-1-X ELEVATOR-HALF-WIDTH)
      (- ELEVATOR-CENTER-Y ELEVATOR-HALF-HEIGHT))


    ;; --------------------------------------------------------
    ;; Elevator 2 - right
    ;; --------------------------------------------------------

    ;; Top
    (list
      (- ELEVATOR-CENTER-2-X ELEVATOR-HALF-WIDTH)
      (- ELEVATOR-CENTER-Y ELEVATOR-HALF-HEIGHT)
      (+ ELEVATOR-CENTER-2-X ELEVATOR-HALF-WIDTH)
      (- ELEVATOR-CENTER-Y ELEVATOR-HALF-HEIGHT))

    ;; Right
    (list
      (+ ELEVATOR-CENTER-2-X ELEVATOR-HALF-WIDTH)
      (- ELEVATOR-CENTER-Y ELEVATOR-HALF-HEIGHT)
      (+ ELEVATOR-CENTER-2-X ELEVATOR-HALF-WIDTH)
      (+ ELEVATOR-CENTER-Y ELEVATOR-HALF-HEIGHT))

    ;; Bottom
    (list
      (+ ELEVATOR-CENTER-2-X ELEVATOR-HALF-WIDTH)
      (+ ELEVATOR-CENTER-Y ELEVATOR-HALF-HEIGHT)
      (- ELEVATOR-CENTER-2-X ELEVATOR-HALF-WIDTH)
      (+ ELEVATOR-CENTER-Y ELEVATOR-HALF-HEIGHT))

    ;; Left
    (list
      (- ELEVATOR-CENTER-2-X ELEVATOR-HALF-WIDTH)
      (+ ELEVATOR-CENTER-Y ELEVATOR-HALF-HEIGHT)
      (- ELEVATOR-CENTER-2-X ELEVATOR-HALF-WIDTH)
      (- ELEVATOR-CENTER-Y ELEVATOR-HALF-HEIGHT))
  ))


;; ============================================================
;; DEFAULT SHELF
;; ============================================================

;; One-sided shelf placed immediately to the right of the right
;; elevator. Its line length exactly matches the elevator height:
;; 2 * ELEVATOR-HALF-HEIGHT = 25.0 reference units.
(define SHELF-GAP 12.0)
(define SHELF-SEGMENT-DEPTH 16.0)
(define SHELF-LENGTH
  (* 2.0 ELEVATOR-HALF-HEIGHT))

(define DEFAULT-SHELF
  (make-shelf
    (+ ELEVATOR-CENTER-2-X
       ELEVATOR-HALF-WIDTH
       SHELF-GAP)
    (- ELEVATOR-CENTER-Y ELEVATOR-HALF-HEIGHT)
    (+ ELEVATOR-CENTER-2-X
       ELEVATOR-HALF-WIDTH
       SHELF-GAP)
    (+ ELEVATOR-CENTER-Y ELEVATOR-HALF-HEIGHT)
    1
    (make-line-color PURPLE-R PURPLE-G PURPLE-B)
    (list
      (make-shelf-segment
        0.0
        (/ SHELF-LENGTH 2.0)
        SHELF-SEGMENT-DEPTH
        (make-line-color PURPLE-R PURPLE-G PURPLE-B))
      (make-shelf-segment
        (/ SHELF-LENGTH 2.0)
        (/ SHELF-LENGTH 2.0)
        SHELF-SEGMENT-DEPTH
        (make-line-color PURPLE-R PURPLE-G PURPLE-B)))))


;; ============================================================
;; SPECTATOR / "YOU ARE HERE" POINT
;; ============================================================

;; Centered on the right elevator.
(define SPECTATOR-X
  ELEVATOR-CENTER-2-X)

;; Positioned at the bottom of the right elevator.
(define SPECTATOR-Y
  (+ ELEVATOR-CENTER-Y ELEVATOR-HALF-HEIGHT))


;; ============================================================
;; DRAWING FUNCTIONS — GENERAL
;; ============================================================


;; ------------------------------------------------------------
;; Draw one straight line.
;;
;; In GIMP 3 Script-Fu, the stroke-coordinate array is passed
;; as the second argument. The array length is inferred from
;; the vector, so do not pass vector-length as a separate arg.
;; ------------------------------------------------------------

(define (draw-straight-line drawable x1 y1 x2 y2 width)
  (let*
    ((stroke
       (vector x1 y1 x2 y2)))

    (gimp-context-set-brush-size width)

    (gimp-paintbrush-default
      drawable
      stroke)))


;; ------------------------------------------------------------
;; Draw a list of line segments.
;; ------------------------------------------------------------

(define (draw-segment-list drawable segments width)
  (if (null? segments)
      #t
      (let*
        ((s  (car segments))
         (x1 (list-ref s 0))
         (y1 (list-ref s 1))
         (x2 (list-ref s 2))
         (y2 (list-ref s 3)))

        ;; Convert reference coordinates to actual image pixels.
        (draw-straight-line
          drawable
          (px x1)
          (py y1)
          (px x2)
          (py y2)
          width)

        (draw-segment-list
          drawable
          (cdr segments)
          width))))


;; ------------------------------------------------------------
;; Fill a rectangle using actual image-pixel coordinates.
;; ------------------------------------------------------------

(define (draw-filled-path-rectangle
         drawable image color
         x y width height)

  (gimp-context-set-foreground
    (list
      (line-color-r color)
      (line-color-g color)
      (line-color-b color)))

  (gimp-image-select-rectangle
    image
    CHANNEL-OP-REPLACE
    x
    y
    width
    height)

  (gimp-drawable-edit-fill
    drawable
    FILL-FOREGROUND)

  (gimp-selection-none image))


;; ------------------------------------------------------------
;; Convert a list of reference-coordinate points into a vector
;; of actual image-pixel coordinates for GIMP polygon selection.
;; ------------------------------------------------------------

(define (reference-points->vector points)
  (list->vector
    (apply append
      (map
        (lambda (point)
          (list
            (px (car point))
            (py (cadr point))))
        points))))


;; ------------------------------------------------------------
;; Draw a filled polygon using reference coordinates.
;; In Script-Fu GIMP 3, gimp-image-select-polygon takes
;; the coordinate vector as argument 3 (no separate count).
;; ------------------------------------------------------------

(define (draw-filled-path-polygon
         drawable image color points)

  (let*
    ((coordinates
       (reference-points->vector points)))

    (gimp-context-set-foreground
      (list
        (line-color-r color)
        (line-color-g color)
        (line-color-b color)))

    (gimp-context-set-antialias #t)

    (gimp-image-select-polygon
      image
      CHANNEL-OP-REPLACE
      coordinates)

    (gimp-drawable-edit-fill
      drawable
      FILL-FOREGROUND)

    (gimp-selection-none image)))


;; ============================================================
;; DRAW BUILDING
;; ============================================================

(define (draw-building-outline drawable black-color)
  (gimp-context-set-foreground
    (list
      (line-color-r black-color)
      (line-color-g black-color)
      (line-color-b black-color)))

  (draw-segment-list
    drawable
    BUILDING-OUTLINE
    (line-width-pixels)))


;; ============================================================
;; DRAW WAREHOUSE BOUNDARY
;; ============================================================

(define (draw-warehouse drawable color width)
  (gimp-context-set-foreground
    (list
      (line-color-r color)
      (line-color-g color)
      (line-color-b color)))

  (draw-segment-list
    drawable
    WAREHOUSE-SEGMENTS
    width))


;; ============================================================
;; DRAW ELEVATORS
;; ============================================================

(define (draw-elevators drawable color width)
  (gimp-context-set-foreground
    (list
      (line-color-r color)
      (line-color-g color)
      (line-color-b color)))

  (draw-segment-list
    drawable
    ELEVATOR-SEGMENTS
    width))


;; ============================================================
;; DRAW SHELVES
;; ============================================================

(define (draw-shelf-segment-rectangle
         drawable image shelf segment side)

  (let*
    ((x1     (shelf-x1 shelf))
     (y1     (shelf-y1 shelf))
     (x2     (shelf-x2 shelf))
     (y2     (shelf-y2 shelf))
     (start  (shelf-segment-start segment))
     (length (shelf-segment-length segment))
     (depth  (shelf-segment-depth segment))
     (color  (shelf-segment-color segment)))

    (gimp-context-set-foreground
      (list
        (line-color-r color)
        (line-color-g color)
        (line-color-b color)))

    ;; The current default shelf is vertical. For a vertical shelf,
    ;; the right side is +X and the left side is -X.
    (if (= x1 x2)
        (let*
          ((top-y       (+ y1 start))
           (rect-y      (py top-y))
           (rect-height (psize length))
           (center-x    (px x1))
           (rect-width  (psize depth))
           (rect-x
             (if (= side 1)
                 center-x
                 (- center-x rect-width))))

          (gimp-image-select-rectangle
            image
            CHANNEL-OP-REPLACE
            rect-x
            rect-y
            rect-width
            rect-height)

          (gimp-drawable-edit-fill
            drawable
            FILL-FOREGROUND)

          (gimp-selection-none image))

        ;; Horizontal shelf support, included so the datatype remains
        ;; reusable for shelves in either orientation.
        (let*
          ((left-x      (+ x1 start))
           (rect-x      (px left-x))
           (rect-width  (psize length))
           (center-y    (py y1))
           (rect-height (psize depth))
           (rect-y
             (if (= side 1)
                 (- center-y rect-height)
                 center-y)))

          (gimp-image-select-rectangle
            image
            CHANNEL-OP-REPLACE
            rect-x
            rect-y
            rect-width
            rect-height)

          (gimp-drawable-edit-fill
            drawable
            FILL-FOREGROUND)

          (gimp-selection-none image)))))


(define (draw-shelf-segments drawable image shelf segments)
  (if (null? segments)
      #t
      (let*
        ((segment (car segments)))

        ;; Every shelf segment is drawn on the right side.
        (draw-shelf-segment-rectangle
          drawable image shelf segment 1)

        ;; A two-sided shelf gets the mirrored rectangle as well.
        (if (= (shelf-side-count shelf) 2)
            (draw-shelf-segment-rectangle
              drawable image shelf segment 2)
            #t)

        (draw-shelf-segments
          drawable
          image
          shelf
          (cdr segments)))))


(define (draw-shelf drawable image shelf width)
  (let*
    ((color    (shelf-color shelf))
     (segments (shelf-segments shelf))
     (x1       (shelf-x1 shelf))
     (y1       (shelf-y1 shelf))
     (x2       (shelf-x2 shelf))
     (y2       (shelf-y2 shelf)))

    ;; Shelf line.
    (gimp-context-set-foreground
      (list
        (line-color-r color)
        (line-color-g color)
        (line-color-b color)))

    (draw-straight-line
      drawable
      (px x1)
      (py y1)
      (px x2)
      (py y2)
      width)

    ;; Shelf segment rectangles.
    (draw-shelf-segments
      drawable
      image
      shelf
      segments)))


;; ============================================================
;; DRAW WAREHOUSE EVACUATION PATHS
;; ============================================================


;; ------------------------------------------------------------
;; Horizontal corridor.
;; Corridor width uses uniform scaling; length uses X scaling.
;; ------------------------------------------------------------

(define (draw-horizontal-warehouse-path
         drawable image color
         x1 x2 center-y corridor-width)

  (let*
    ((band-width
       (psize corridor-width))

     (rect-x
       (px x1))

     (rect-y
       (- (py center-y)
          (/ band-width 2.0)))

     (rect-width
       (- (px x2)
          (px x1))))

    (draw-filled-path-rectangle
      drawable image color
      rect-x
      rect-y
      rect-width
      band-width)))


;; ------------------------------------------------------------
;; Vertical corridor.
;; Corridor width uses uniform scaling; length uses Y scaling.
;; ------------------------------------------------------------

(define (draw-vertical-warehouse-path
         drawable image color
         center-x y1 y2 corridor-width)

  (let*
    ((band-width
       (psize corridor-width))

     (rect-x
       (- (px center-x)
          (/ band-width 2.0)))

     (rect-y
       (py y1))

     (rect-height
       (- (py y2)
          (py y1))))

    (draw-filled-path-rectangle
      drawable image color
      rect-x
      rect-y
      band-width
      rect-height)))


;; ------------------------------------------------------------
;; Complete warehouse path network:
;;   1. Upper-left filled bay / alcove.
;;   2. Left vertical feeder.
;;   3. Main horizontal corridor.
;;   4. Right vertical corridor.
;;   5. Bottom-center exit branch.
;;   6. Westward exit extension.
;;
;; The path rectangles overlap at their junctions to avoid gaps.
;; ------------------------------------------------------------

(define (draw-warehouse-paths drawable image color)

  ;; ----------------------------------------------------------
  ;; 1. UPPER-LEFT FILLED BAY / ALCOVE
  ;; Wide at the top, narrowing into the left feeder.
  ;; ----------------------------------------------------------

  (draw-filled-path-polygon
    drawable
    image
    color
    (list
      (list 150.0 420.0)
      (list 215.0 420.0)
      (list 215.0 432.0)
      (list 181.0 445.0)
      (list 181.0 490.0)
      (list 165.0 490.0)
      (list 165.0 445.0)
      (list 150.0 445.0)
    ))


  ;; ----------------------------------------------------------
  ;; 2. LEFT VERTICAL FEEDER
  ;; Runs from the upper-left bay to the main corridor.
  ;; ----------------------------------------------------------

  (draw-vertical-warehouse-path
    drawable
    image
    color
    PATH-LEFT-X
    438.0
    498.0
    WAREHOUSE-PATH-WIDTH)


  ;; ----------------------------------------------------------
  ;; 3. MAIN HORIZONTAL CORRIDOR
  ;; X = 165..330, centered at Y = 490.
  ;; ----------------------------------------------------------

  (draw-horizontal-warehouse-path
    drawable
    image
    color
    PATH-MAIN-X1
    PATH-MAIN-X2
    PATH-MAIN-Y
    WAREHOUSE-PATH-WIDTH)


  ;; ----------------------------------------------------------
  ;; 4. RIGHT VERTICAL CORRIDOR
  ;; Starts at the top warehouse edge and continues below the
  ;; bottom boundary toward the lower-right exit.
  ;; ----------------------------------------------------------

  (draw-vertical-warehouse-path
    drawable
    image
    color
    PATH-RIGHT-X
    420.0
    516.0
    WAREHOUSE-PATH-WIDTH)


  ;; ----------------------------------------------------------
  ;; 5. BOTTOM-CENTER EXIT BRANCH
  ;; Connects the main corridor to the bottom exit.
  ;; ----------------------------------------------------------

  (draw-vertical-warehouse-path
    drawable
    image
    color
    PATH-BOTTOM-X
    490.0
    520.0
    WAREHOUSE-PATH-WIDTH)


  ;; ----------------------------------------------------------
  ;; 6. WESTWARD EXIT EXTENSION
  ;; Widens and angles outward beyond the west warehouse wall.
  ;; ----------------------------------------------------------

  (draw-filled-path-polygon
    drawable
    image
    color
    (list
      (list 135.0 474.0)
      (list 178.0 482.0)
      (list 178.0 498.0)
      (list 135.0 506.0)
    ))
  )


;; ============================================================
;; DRAW SPECTATOR POINT
;; ============================================================

(define (draw-spectator-point drawable image)
  (gimp-context-set-foreground
    (list
      BLUE-R
      BLUE-G
      BLUE-B))

  (let*
    ((radius
       (psize BASE-SPECTATOR-RADIUS))

     ;; Convert the reference position to actual pixels.
     (center-x
       (px SPECTATOR-X))

     (center-y
       (py SPECTATOR-Y)))

    (gimp-image-select-ellipse
      image
      CHANNEL-OP-REPLACE
      (- center-x radius)
      (- center-y radius)
      (* 2 radius)
      (* 2 radius))

    (gimp-drawable-edit-fill
      drawable
      FILL-FOREGROUND)

    (gimp-selection-none image)))


;; ============================================================
;; MAIN
;; ============================================================

(define (script-fu-draw-building-outline)

  (script-fu-use-v3)

  (let*
    ((image
       (gimp-image-new
         IMAGE-WIDTH
         IMAGE-HEIGHT
         RGB))

     (layer
       (gimp-layer-new
         image
         "Building Outline"
         IMAGE-WIDTH
         IMAGE-HEIGHT
         RGBA-IMAGE
         100
         LAYER-MODE-NORMAL))

     (green-line
       (make-line-color
         GREEN-R
         GREEN-G
         GREEN-B))

     (black-line
       (make-line-color
         BLACK-R
         BLACK-G
         BLACK-B))

     ;; Automatically scales with image size.
     (line-width
       (line-width-pixels)))


    ;; Add layer to image.
    (gimp-image-insert-layer
      image
      layer
      0
      0)


    ;; White background.
    (gimp-drawable-fill
      layer
      FILL-WHITE)


    ;; Reset GIMP context.
    (gimp-context-set-defaults)
    (gimp-context-set-default-colors)


    ;; --------------------------------------------------------
    ;; Draw all elements.
    ;; --------------------------------------------------------

    ;; Draw filled green evacuation corridors first, so that
    ;; the building outlines, elevators, shelf, and blue marker
    ;; remain visible above them.
    (draw-warehouse-paths
      layer
      image
      green-line)


    ;; Main black building outline.
    (draw-building-outline
      layer
      black-line)


    ;; Green warehouse boundary.
    (draw-warehouse
      layer
      green-line
      line-width)


    ;; Two elevator rectangles.
    (draw-elevators
      layer
      black-line
      line-width)


    ;; Default purple one-sided shelf, immediately right of the
    ;; right elevator, with two rectangles on its right side.
    ;; Note: the supplied right-corridor coordinates overlap the
    ;; shelf footprint. The shelf is intentionally drawn later so
    ;; that the purple shelf remains visible over the green path.
    (draw-shelf
      layer
      image
      DEFAULT-SHELF
      line-width)


    ;; Blue spectator marker.
    (draw-spectator-point
      layer
      image)


    ;; Display the finished image.
    (gimp-display-new
      image)))


;; ============================================================
;; RUN
;; ============================================================

(script-fu-draw-building-outline)
