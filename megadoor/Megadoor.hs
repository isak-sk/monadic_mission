import Data.List
{-
t = a (mod n)
a öppningstid
n antalet stadier
om t uppfyller alla villkor
samtidigt -> dörren är öppen

chinese system

solve 2 systems in a row, then just combine with a fold

-}

egcd :: Integer -> Integer -> (Integer, Integer, Integer)
egcd a 0 = (abs a, signum a, 0)
egcd a b =
  let (g, x, y) = egcd b (a `mod` b)
  in (g, y, x - (a `div` b) * y)


combine :: (Integer, Integer) -> (Integer, Integer)
        -> (Integer, Integer)
combine (a, m) (b, n) =
  let
    (g, inv, _) = egcd m n
    k = (((b - a) `div` g) * inv) `mod` (n `div` g)
    newM = m * (n `div` g)
    newA = (a + m * k) `mod` newM
  in (newA, newM)


solveChinese :: [(Integer, Integer)] -> (Integer, Integer)
solveChinese = foldl1 combine

toTuple :: String -> (Integer, Integer)
toTuple s = case words s of
  [a, b] -> (read a, read b)
  _      -> error "invalid"

toTuples :: [String] -> [(Integer, Integer)]
toTuples = map toTuple


main :: IO ()
main = do
  text <- readFile "../inputs/inputdoor.txt"
  putStrLn "Congruences:"
  print $ toTuples $ lines text
  putStrLn "Solutions:"
  print $ solveChinese $ toTuples $ lines text
